"""Make a movable review folder and verify every member of the zip."""
from pathlib import Path
import re
import shutil
import zipfile

root = Path('dist/cfx2')
index = root / 'Gallery.html'
images = [root / src for src in re.findall(r'<img [^>]*src="([^"]+)"', index.read_text())]
assert len(set(images)) == len(images) == 22, 'Render all review angles before packaging'
license_file = root / 'LICENSE'
shutil.copyfile('LICENSE', license_file)
files = [index, license_file, *images, root / 'Plate-Study.usdz']
files.extend(root / ('Concert-Grand.' + suffix) for suffix in ('blend', 'sc', 'usdz'))
assert (root / 'Concert-Grand.sc').read_bytes() == Path('target/cfx2/piano8.sc').read_bytes()
out = root / 'Concert-Grand-Review.zip'
with zipfile.ZipFile(out, 'w', compression=zipfile.ZIP_DEFLATED, compresslevel=3) as bundle:
    for f in files:
        assert f.parent == root and f.stat().st_size > 0
        bundle.write(f, 'Concert Grand/' + f.name,
                     compress_type=zipfile.ZIP_STORED if f.suffix == '.png' else zipfile.ZIP_DEFLATED)
with zipfile.ZipFile(out) as bundle:
    assert bundle.testzip() is None
    assert len(bundle.namelist()) == len(files)
print(f'{len(images)} views, {len(files)} files verified in {out}')
