"""Compute the light of the pianos for the live view and pack their surfaces:

    BLENDER_FOLDER/VERSION/python/bin/python art/cfx/bake.py BLENDER [SAMPLES [MAKE ...]]

Writes models/*.scene. grand.py and solids.py must have run for each MAKE.
"""
import os
import subprocess
import sys
import time
from pathlib import Path

root = Path(__file__).resolve().parents[2]
blender = sys.argv[1]
samples = sys.argv[2] if len(sys.argv) > 2 else '64'
makes = sys.argv[3:] or ['yamaha', 'steinway', 'fazioli', 'bosendorfer']
logs = root / 'target/cfx2/logs'
logs.mkdir(parents=True, exist_ok=True)

def run(name, command, **settings):
    env = dict(os.environ, PYTHONUTF8='1', **settings)
    started = time.time()
    with open(logs / (name + '.log'), 'w', encoding='utf-8') as log:
        code = subprocess.run(command, cwd=root, env=env, stdout=log, stderr=subprocess.STDOUT).returncode
    print(name, 'fertig' if code == 0 else 'FEHLER', round(time.time() - started), 's', flush=True)
    return code == 0

good = True
for make in makes:
    for view, name in (('piano', 'open,front-open,front-shut'), ('action', 'front-open')):
        ok = run(f'{make}-{view}', [blender, '-b', '--factory-startup', '--python-exit-code', '1', '-P',
                 str(root / 'art/cfx/studio.py'), '--', '8', name, '2080', samples], MAKE=make, LIVE=view)
        shots = ('side', 'front') if view == 'piano' else ('action',)
        good &= ok and run(f'{make}-{view}-pack', [sys.executable, str(root / 'art/cfx/pack.py'), *shots], MAKE=make)
sys.exit(0 if good else 1)
