"""Work through jobs.txt with Blender. Started by render.bat:

    BLENDER_FOLDER/VERSION/python/bin/python jobs.py BLENDER

Needs the scene in art/cfx/scene and writes the pictures to dist/cfx2. OpenCV
goes into target/cfx2/python, so that Blender itself stays as it is.
"""
import os
import shutil
import subprocess
import sys
import time
from pathlib import Path

root = Path(__file__).resolve().parents[2]
work, dest, extra = root / 'target/cfx2', root / 'dist/cfx2', root / 'target/cfx2/python'

def libraries():
    check = [sys.executable, '-c', f'import sys;sys.path.append({str(extra)!r});import cv2']
    if subprocess.run(check, capture_output=True).returncode == 0:
        return
    print('OpenCV wird einmalig geladen (etwa 40 MB) ...', flush=True)
    if subprocess.run([sys.executable, '-m', 'pip', '--version'], capture_output=True).returncode:
        subprocess.run([sys.executable, '-m', 'ensurepip', '--user'], check=True)
    subprocess.run([sys.executable, '-m', 'pip', 'install', '--quiet', '--disable-pip-version-check',
                    '--no-deps', '--target', str(extra), 'opencv-python-headless'], check=True)
    subprocess.run(check, check=True)

def run(blender, line, log):
    settings, _, args = line.partition('|')
    env = dict(os.environ, PYTHONUTF8='1', **dict(s.split('=', 1) for s in settings.split()))
    # The first job on a new card can wait minutes for its kernels.
    command = [blender, '-b', '--factory-startup', '--python-exit-code', '1',
               '-P', str(root / 'art/cfx/studio.py'), '--', *args.split()]
    print('\n' + line, flush=True)
    started = time.time()
    with subprocess.Popen(command, cwd=root, env=env, stdout=subprocess.PIPE, stderr=subprocess.STDOUT,
                          text=True, encoding='utf-8', errors='replace') as job:
        for text in job.stdout:
            log.write(text)
            if text.startswith(('Device', 'Frame', 'Pads', 'Keys', 'Visible')) or 'Error' in text:
                print('  ' + text.rstrip(), flush=True)
                log.flush()
    text = f'{"Fertig" if job.returncode == 0 else "FEHLER"} nach {time.time() - started:.0f} s'
    log.write(text + '\n')
    print('  ' + text, flush=True)
    return job.returncode == 0

if __name__ == '__main__':
    for folder in (work, dest):
        folder.mkdir(parents=True, exist_ok=True)
    for file in (root / 'art/cfx/scene').iterdir():
        shutil.copy(file, work)
    libraries()
    jobs = [s.strip() for s in (root / 'art/cfx/jobs.txt').read_text(encoding='utf-8').splitlines()]
    with open(dest / 'render.log', 'w', encoding='utf-8') as log:
        good = [run(sys.argv[1], s, log) for s in jobs if s and not s.startswith('#')]
    sys.exit(0 if all(good) else 1)
