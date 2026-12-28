"""Puts the files of the release archives, byte for byte, into the npm package, the plugin and the Homebrew formula."""

import gzip
import hashlib
import io
import json
import pathlib
import sys
import tarfile
import zipfile

NAME = "setsuzoku"
MACHINES = ["x86_64", "aarch64"]
here = pathlib.Path(sys.argv[1])
dist = pathlib.Path(sys.argv[2])
version = sys.argv[3]


def with_version(place):
    about = json.loads(place.read_text())
    about["version"] = version
    return (json.dumps(about, indent=2) + "\n").encode()


files, hashes = {}, {}
for machine in MACHINES:
    archive = (dist / f"{NAME}-linux-{machine}.tar.gz").read_bytes()
    hashes[machine] = hashlib.sha256(archive).hexdigest()
    with tarfile.open(fileobj=io.BytesIO(archive)) as opened:
        for one in opened.getmembers():
            if one.isfile():
                place = f"Linux-{machine}/{NAME}" if one.name == NAME else one.name
                files[place] = (opened.extractfile(one).read(), one.name == NAME)
files[f"bin/{NAME}"] = ((here / "npm/bin" / NAME).read_bytes(), True)

npm = files | {
    "package.json": (with_version(here / "npm/package.json"), False),
    "README.md": ((here / "npm/README.md").read_bytes(), False),
}
packed = io.BytesIO()
with tarfile.open(fileobj=packed, mode="w", format=tarfile.USTAR_FORMAT) as made:
    for place, (text, runs) in sorted(npm.items()):
        one = tarfile.TarInfo(f"package/{place}")
        one.size, one.mode = len(text), 0o755 if runs else 0o644
        made.addfile(one, io.BytesIO(text))
(dist / f"{NAME}-npm.tgz").write_bytes(gzip.compress(packed.getvalue(), mtime=0))

plugin = files | {
    ".claude-plugin/plugin.json": (with_version(here / "plugin/plugin.json"), False),
    "hooks/hooks.json": ((here / "plugin/hooks.json").read_bytes(), False),
    "hooks/hook.sh": ((here / "plugin/hook.sh").read_bytes(), True),
}
with zipfile.ZipFile(dist / f"{NAME}-claude-plugin.zip", "w", zipfile.ZIP_DEFLATED, compresslevel=9) as made:
    for place, (text, runs) in sorted(plugin.items()):
        one = zipfile.ZipInfo(place)
        one.create_system, one.compress_type = 3, zipfile.ZIP_DEFLATED
        one.external_attr = (0o100755 if runs else 0o100644) << 16
        made.writestr(one, text)

formula = (here / f"{NAME}.rb").read_text().replace("{version}", version)
for machine in MACHINES:
    formula = formula.replace(f"{{{machine}}}", hashes[machine])
(dist / f"{NAME}.rb").write_text(formula)
