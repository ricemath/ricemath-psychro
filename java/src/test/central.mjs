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
import zipfile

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
        # Given the tested jar and credentials, preparation must preserve native bytes.
        root = Path(directory) / 'project'
        (root / 'java/target').mkdir(parents=True)
        (root / 'java/pom.xml').write_bytes(Path('java/pom.xml').read_bytes())
        jar = root / f'java/target/ricemath-psychro-{version}.jar'
        entries = {'native/linux-x86_64/library.so': b'native bytes',
                   'META-INF/LICENSE-MIT': b'license bytes'}
        with zipfile.ZipFile(jar, 'w') as archive:
            for name, content in entries.items():
                archive.writestr(name, content)
        credentials = {name: 'test-only' for name in (
            'MAVEN_CENTRAL_USERNAME', 'MAVEN_CENTRAL_PASSWORD',
            'MAVEN_GPG_PRIVATE_KEY', 'MAVEN_GPG_PASSPHRASE')}
        with patch.object(central, 'ROOT', root), patch.dict(os.environ, credentials), \
                patch('sys.argv', ['central.py', '--prepare']), patch('subprocess.run') as signing:
            central.main()
            signing.assert_called_once()
            for name, content in entries.items():
                assert (root / 'java/src/main/resources' / name).read_bytes() == content
`;
  const result = spawnSync('python3', ['-I', '-c', script], {
    encoding: 'utf8', timeout: 10000,
  });
  assert.equal(result.status, 0, result.stdout + result.stderr);
});
