#!/usr/bin/env python3
"""scripts/check_license_agreement.py - every license statement of the repository names the license the director chose.

THE DECISION (the director, 2026-12-18; docs/decisions/project_pgen_license_is_apache_2_0.md): PGEN's own work is licensed
under the Apache License 2.0, SPDX identifier `Apache-2.0`, in every crate.

THE FINDING (docs/tasks/PARSER-PUBLISH.md, decision 4, read 2026-12-18 when GRAMORPH asked which license applies to the crate
it links): the root LICENSE had been the text of the Apache License 2.0 since the first commit (2295bdfc0) and README.md said
Apache-2.0, while rust/Cargo.toml declared `license = "MIT"` from 2025-09-02 (2baa468f0) and the other four manifests declared
none. Nothing compared them. PARSER-PUBLISH makes one crate per parser, so a new manifest is the next place where a missing or
different license would appear.

WHAT IS HELD, on the index (what a commit records, as the pre-commit hook and CI see it):
  - LICENSE is the text of the Apache License, Version 2.0 (its two title lines open the file);
  - README.md names `Apache-2.0`;
  - every tracked Cargo.toml that has a [package] table, outside the vendored trees (check_generated_artifacts.py's
    VENDORED_INPUTS, one list), declares `license = "Apache-2.0"` and no `license-file`. A manifest with no [package]
    table (a workspace root) declares no license and is passed. A submodule is one gitlink in the index, so the manifests
    inside a submodule are its upstream's and are never read.

EXIT 0 every statement agrees; 1 one disagrees (each is named on stderr); 2 the check could not read its subject.
USAGE  check_license_agreement.py [--self-test]
"""
import fnmatch
from pathlib import Path
import subprocess
import sys
import tomllib

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / 'scripts'))
from check_generated_artifacts import VENDORED_INPUTS  # noqa: E402  (one list of the vendored trees, never two)

LICENSE_ID = 'Apache-2.0'
LICENSE_TITLE = ('Apache License', 'Version 2.0, January 2004')
DECISION = 'docs/decisions/project_pgen_license_is_apache_2_0.md'


def breaches(files, vendored=VENDORED_INPUTS):
    """`files` maps an index path to its bytes (every Cargo.toml of the index, LICENSE and README.md when present).
    Returns one (path, what is wrong) per disagreement."""
    found = []
    text = files.get('LICENSE')
    if text is None:
        found.append(('LICENSE', 'missing: the license text is not in the index'))
    else:
        lines = [line.strip() for line in text.decode('utf-8', 'replace').splitlines() if line.strip()]
        if tuple(lines[:2]) != LICENSE_TITLE:
            found.append(('LICENSE', f'does not open with the title of the Apache License 2.0 ({LICENSE_TITLE[0]!r}, '
                                     f'{LICENSE_TITLE[1]!r}); it opens with {lines[:2]!r}'))
    readme = files.get('README.md')
    if readme is None:
        found.append(('README.md', 'missing'))
    elif LICENSE_ID.encode() not in readme:
        found.append(('README.md', f'does not name {LICENSE_ID}'))
    for path in sorted(files):
        if path.rsplit('/', 1)[-1] != 'Cargo.toml' or any(fnmatch.fnmatchcase(path, p) for p in vendored):
            continue
        try:
            manifest = tomllib.loads(files[path].decode('utf-8'))
        except (UnicodeDecodeError, tomllib.TOMLDecodeError) as error:
            found.append((path, f'cannot be read as TOML: {error}'))
            continue
        package = manifest.get('package')
        if package is None:
            continue
        if 'license-file' in package:
            found.append((path, f'declares `license-file`; declare `license = "{LICENSE_ID}"` instead'))
        declared = package.get('license')
        if declared != LICENSE_ID:
            what = 'no license' if declared is None else f'license = {declared!r}'
            found.append((path, f'declares {what}; the repository\'s license is `license = "{LICENSE_ID}"`'))
    return found


def git(*args):
    return subprocess.run(['git', '-C', str(ROOT), *args], check=True, capture_output=True).stdout


def index_files():
    paths = [p for p in git('ls-files', '-z').decode().split('\0') if p]
    wanted = [p for p in paths if p in ('LICENSE', 'README.md') or p.rsplit('/', 1)[-1] == 'Cargo.toml']
    return {p: git('show', f':{p}') for p in wanted}


def self_test_failures():
    apache = b'\n                                 Apache License\n                           Version 2.0, January 2004\n'
    readme = b'- **License** - Apache-2.0, see LICENSE.\n'
    good = b'[package]\nname = "x"\nversion = "0.1.0"\nlicense = "Apache-2.0"\n'

    def base(**extra):
        files = {'LICENSE': apache, 'README.md': readme, 'rust/Cargo.toml': good}
        files.update(extra)
        return files

    cases = (
        ('every statement agrees', base(), []),
        ('a manifest declaring MIT', base(**{'a/Cargo.toml': good.replace(b'Apache-2.0', b'MIT')}), ['a/Cargo.toml']),
        ('a manifest declaring a dual license', base(**{'a/Cargo.toml': good.replace(b'"Apache-2.0"', b'"MIT OR Apache-2.0"')}),
         ['a/Cargo.toml']),
        ('a manifest declaring none', base(**{'a/Cargo.toml': b'[package]\nname = "a"\n'}), ['a/Cargo.toml']),
        ('a manifest naming a license file', base(**{'a/Cargo.toml': good + b'license-file = "LICENSE"\n'}), ['a/Cargo.toml']),
        ('a license inherited from a workspace', base(**{'a/Cargo.toml': b'[package]\nname = "a"\nlicense.workspace = true\n'}),
         ['a/Cargo.toml']),
        ('a workspace root with no [package]', base(**{'Cargo.toml': b'[workspace]\nmembers = ["a"]\n'}), []),
        ('a vendored manifest keeps its upstream\'s license',
         base(**{'regex_corpus_bundle/third_party/upstream/x/Cargo.toml': good.replace(b'Apache-2.0', b'MIT')}), []),
        ('a manifest that is no TOML', base(**{'a/Cargo.toml': b'[package\n'}), ['a/Cargo.toml']),
        ('a file whose name only ends like a manifest', base(**{'docs/NotCargo.toml': b'license = "MIT"\n'}), []),
        ('LICENSE holding another license', base(LICENSE=b'MIT License\n\nCopyright (c)\n'), ['LICENSE']),
        ('README.md naming another license', base(**{'README.md': b'License: MIT\n'}), ['README.md']),
    )
    failed = 0
    for label, files, want in cases:
        got = [path for path, _ in breaches(files)]
        if got != want:
            print(f'self-test: FAIL: {label}: got {got}, want {want}', file=sys.stderr)
            failed += 1
    missing = {'rust/Cargo.toml': good}
    if sorted(path for path, _ in breaches(missing)) != ['LICENSE', 'README.md']:
        print('self-test: FAIL: a missing LICENSE and README.md are not named', file=sys.stderr)
        failed += 1
    return failed, len(cases) + 1


def self_test():
    failed, cases = self_test_failures()
    if failed:
        return 1
    print(f'check_license_agreement self-test: {cases} cases, all hold')
    return 0


def main(argv):
    if argv[1:] == ['--self-test']:
        return self_test()
    if argv[1:]:
        print(__doc__.split('USAGE', 1)[1].strip(), file=sys.stderr)
        return 2
    if self_test_failures()[0]:
        print('LICENSE-AGREEMENT: the self-test fails, so this reading is not trusted (run --self-test)', file=sys.stderr)
        return 2
    try:
        files = index_files()
    except subprocess.CalledProcessError as error:
        print(f'LICENSE-AGREEMENT: cannot read the index: {error}', file=sys.stderr)
        return 2
    manifests = [p for p in files if p.rsplit('/', 1)[-1] == 'Cargo.toml']
    if not manifests:
        print('LICENSE-AGREEMENT: the index holds no Cargo.toml; a check that cannot inspect its subject says so',
              file=sys.stderr)
        return 2
    found = breaches(files)
    if found:
        for path, what in found:
            print(f'LICENSE-AGREEMENT: {path}: {what}', file=sys.stderr)
        print(f'LICENSE-AGREEMENT: {len(found)} statement(s) disagree with {LICENSE_ID} ({DECISION})', file=sys.stderr)
        return 1
    print(f'LICENSE-AGREEMENT: LICENSE, README.md and {len(manifests)} manifest(s) say {LICENSE_ID}')
    return 0


if __name__ == '__main__':
    sys.exit(main(sys.argv))
