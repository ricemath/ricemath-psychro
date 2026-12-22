import { spawnSync } from 'node:child_process';
import assert from 'node:assert/strict';
import test from 'node:test';

// Simulate Central responses and credentials without network access or signing keys.
test('Central preflight skips existing versions, fails closed, and diagnoses missing secrets', () => {
  const script = String.raw`
import importlib.util
import io
import os
from pathlib import Path
import tempfile
import urllib.error
from unittest.mock import patch
import xml.etree.ElementTree as ET

spec = importlib.util.spec_from_file_location('central', 'java/tools/central.py')
central = importlib.util.module_from_spec(spec)
spec.loader.exec_module(central)
version = ET.parse('java/pom.xml').findtext('m:version', namespaces=central.NS)
with tempfile.TemporaryDirectory() as directory:
    output = Path(directory) / 'output'
    environment = {'GITHUB_REF_NAME': 'v' + version, 'GITHUB_OUTPUT': str(output)}
    with patch.dict(os.environ, environment, clear=True), patch('sys.argv', ['central.py']):
        with patch('urllib.request.urlopen') as request:
            request.return_value.__enter__.return_value.status = 200
            central.main()
            assert output.read_text() == 'exists=true\n'
        output.write_text('')
        with patch('urllib.request.urlopen', side_effect=urllib.error.HTTPError(
                'https://central', 404, 'missing', {}, io.BytesIO())):
            central.main()
            assert output.read_text() == 'exists=false\n'
        output.write_text('')
        with patch('urllib.request.urlopen', side_effect=urllib.error.HTTPError(
                'https://central', 503, 'unavailable', {}, io.BytesIO())):
            try:
                central.main()
                raise AssertionError('server failure was ignored')
            except urllib.error.HTTPError:
                assert output.read_text() == ''
        with patch.dict(os.environ, {'GITHUB_REF_NAME': 'wrong-tag'}):
            try:
                central.main()
                raise AssertionError('tag mismatch was ignored')
            except SystemExit as error:
                assert 'tag must equal' in str(error)
        with patch('sys.argv', ['central.py', '--prepare']), patch('subprocess.run') as signing:
            try:
                central.main()
                raise AssertionError('missing secrets were ignored')
            except SystemExit as error:
                assert all(name in str(error) for name in (
                    'MAVEN_CENTRAL_USERNAME', 'MAVEN_CENTRAL_PASSWORD',
                    'MAVEN_GPG_PRIVATE_KEY', 'MAVEN_GPG_PASSPHRASE'))
                signing.assert_not_called()
`;
  const result = spawnSync('python3', ['-I', '-c', script], {
    encoding: 'utf8', timeout: 10000,
  });
  assert.equal(result.status, 0, result.stdout + result.stderr);
});
