import json,sys
from pathlib import Path
base=Path('target/cfx2/piano'+sys.argv[1])
r=json.loads(base.with_suffix('.audit').read_text())
if isinstance(r,dict):
    print(r.get('error'));sys.exit(1)
z=r[-2]
print('bodies',r[-1]['body_count'],'sketches',sum('dof' in x for x in r),'failures',[(i,x.get('dof')) for i,x in enumerate(r) if x.get('dof',0)!=0 or x.get('failing')])
print('clashes',z['count'],'unchecked',z['unchecked'],z['budget_exceeded'],z['truncated'])
for pair in z['interferences'][:30]: print(pair['a'],pair['b'],round(pair['volume_mm3'],2),[round(x,1) for x in pair['center']])
for b in r[-1]['bodies']:
    if b['name'] in ['Keybed','Bent_rim','Main_lid','Solid_music_desk']:print(b['name'],b['bbox'])
sys.exit(1 if z['count'] or z['budget_exceeded'] or z['truncated'] or z['unchecked'] or any(x.get('dof') or x.get('failing') for x in r) else 0)
