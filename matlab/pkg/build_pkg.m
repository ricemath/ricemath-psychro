function archive = build_pkg(out_dir, mex_file)
    % BUILD_PKG  Write the Octave package tarball of the ricemath psychro functions.
    %
    %   archive = build_pkg(out_dir, mex_file)
    %
    %   out_dir is a folder outside the source tree. mex_file is the built MEX file.
    %   The result is the path of out_dir/ricemath-psychro-<version>.tar.gz. Nothing is
    %   written into the source tree. The INDEX file needs python3.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    pkg_dir = fileparts(mfilename('fullpath'));
    root = fileparts(fileparts(pkg_dir));
    description = fileread(fullfile(pkg_dir, 'DESCRIPTION'));
    tok = regexp(description, 'Version: (\S+)', 'tokens', 'once');
    name = 'ricemath-psychro';
    stage = fullfile(out_dir, name);
    inst = fullfile(stage, 'inst');
    make_dir(out_dir);
    make_dir(stage);
    make_dir(inst);
    make_dir(fullfile(inst, '+ricemath'));
    copy(fullfile(root, 'matlab', 'src', '*.m'), inst);
    copy(fullfile(root, 'matlab', 'generated', '+ricemath', '*'), fullfile(inst, '+ricemath'));
    copy(mex_file, inst);
    copy(fullfile(pkg_dir, 'DESCRIPTION'), stage);
    copy(fullfile(root, 'LICENSE-MIT'), stage);
    copy(fullfile(root, 'LICENSE-APACHE'), stage);
    % Octave requires a file with the name COPYING: it holds both licences.
    write_text(fullfile(stage, 'COPYING'), [fileread(fullfile(root, 'LICENSE-MIT')), ...
                                            fileread(fullfile(root, 'LICENSE-APACHE'))]);
    write_text(fullfile(stage, 'INDEX'), index_text(root));
    tar_file = fullfile(out_dir, [name '-' tok{1} '.tar']);
    tar(tar_file, name, out_dir);
    gzip(tar_file);
    delete(tar_file);
    archive = [tar_file '.gz'];
end

function text = index_text(root)
    % The INDEX lists every export that the generator binds.
    script = fullfile(root, 'tools', 'matlab', 'gen_mex.py');
    [status, out] = system(sprintf('python3 -I "%s" --list', script));
    if status ~= 0
        error('ricemath:psychro:build', 'gen_mex.py --list failed: %s', out);
    end
    names = strsplit(strtrim(out), "\n");
    lines = sprintf(' ricemath.psychro.%s\n', names{:});
    text = sprintf('ricemath-psychro >> Psychrometrics\nMoist air\n%s', lines);
end

function make_dir(path)
    if ~exist(path, 'dir')
        [ok, message] = mkdir(path);
        if ~ok
            error('ricemath:psychro:build', 'cannot make %s: %s', path, message);
        end
    end
end

function copy(from, to)
    [ok, message] = copyfile(from, to);
    if ~ok
        error('ricemath:psychro:build', 'cannot copy %s: %s', from, message);
    end
end

function write_text(path, text)
    fid = fopen(path, 'w');
    if fid < 0
        error('ricemath:psychro:build', 'cannot write %s', path);
    end
    fwrite(fid, text);
    fclose(fid);
end
