function test_pkg()
    % TEST_PKG  Build, install, load and remove the Octave package (run by run_tests).
    %
    %   Copyright (c) 2026 Kevin J. Rice
    disp('use test(''test_pkg'')');
end

%!function out = tree_files(folder)
%!  % Every file and folder below folder, with sizes.
%!  out = {};
%!  entries = dir(folder);
%!  for k = 1:numel(entries)
%!    e = entries(k);
%!    if any(strcmp(e.name, {'.', '..'}))
%!      continue
%!    end
%!    full = fullfile(folder, e.name);
%!    out{end + 1} = sprintf('%s %d', full, e.bytes * ~e.isdir);
%!    if e.isdir
%!      out = [out, tree_files(full)];
%!    end
%!  end
%!endfunction

%!function restore(prefix, arch, list, search_path, folders)
%!  if any(strcmp(cellfun(@(p) p.name, pkg('list'), 'UniformOutput', false), 'ricemath-psychro'))
%!    pkg('unload', 'ricemath-psychro');
%!    pkg('uninstall', '-local', 'ricemath-psychro');
%!  end
%!  pkg('prefix', prefix, arch);
%!  path(search_path);
%!  list_dir = fileparts(list);
%!  if ~exist(list_dir, 'dir')
%!    mkdir(list_dir);
%!  end
%!  pkg('local_list', list);
%!  confirm_recursive_rmdir(false, 'local');
%!  for k = 1:numel(folders)
%!    if exist(folders{k}, 'dir')
%!      rmdir(folders{k}, 's');
%!    end
%!  end
%!endfunction

%!test
%! tests = fileparts(which('test_pkg'));
%! matlab_dir = fileparts(tests);
%! mex_file = which('ricemath_psychro_mex');
%! assert(~isempty(mex_file));
%! before = tree_files(matlab_dir);
%! out_dir = tempname();
%! prefix_dir = tempname();
%! [old_prefix, old_arch] = pkg('prefix');
%! old_list = pkg('local_list');
%! old_path = path();
%! cleanup = onCleanup(@() restore(old_prefix, old_arch, old_list, old_path, ...
%!                                 {out_dir, prefix_dir}));
%! addpath(fullfile(matlab_dir, 'pkg'));
%! archive = build_pkg(out_dir, mex_file);
%! assert(~isempty(regexp(archive, 'ricemath-psychro-[0-9.]+\.tar\.gz$', 'once')));
%! % Only the installed package may supply the functions. pkg install changes the folder,
%! % so no relative path entry may stay on the path either.
%! sources = {fullfile(matlab_dir, 'src'), fullfile(matlab_dir, 'generated'), ...
%!            fileparts(mex_file)};
%! entries = strsplit(path(), pathsep);
%! for k = 1:numel(entries)
%!   full = make_absolute_filename(entries{k});
%!   relative = ~strcmp(entries{k}, '.') && ~is_absolute_filename(entries{k});
%!   if relative || any(strcmp(full, sources))
%!     rmpath(entries{k});
%!     if ~any(strcmp(full, sources))
%!       addpath(full);
%!     end
%!   end
%! end
%! mkdir(prefix_dir);
%! pkg('prefix', prefix_dir, prefix_dir);
%! pkg('local_list', fullfile(prefix_dir, 'list'));
%! pkg('install', '-local', archive);
%! pkg('load', 'ricemath-psychro');
%! clear('ricemath_psychro_mex');
%! assert(strncmp(which('ricemath_psychro_mex'), prefix_dir, numel(prefix_dir)));
%! assert(strncmp(which('ricemath_psychro_call'), prefix_dir, numel(prefix_dir)));
%! assert(ricemath.psychro.t_kelvin_from_t_celsius_si(0), 273.15);
%! assert(tree_files(matlab_dir), before);

%!test
%! % The DESCRIPTION version is the crate version.
%! root = fileparts(fileparts(fileparts(which('test_pkg'))));
%! want = regexp(fileread(fullfile(root, 'Cargo.toml')), '\nversion = "([^"]+)"', 'tokens', 'once');
%! text = fileread(fullfile(root, 'matlab', 'pkg', 'DESCRIPTION'));
%! have = regexp(text, 'Version: (\S+)', 'tokens', 'once');
%! assert(have{1}, want{1});
