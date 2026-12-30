"""Tuning pins follow their own swept row. All cap widths are normal to the bridge."""
for (nm,a,b,r,k),(x,y,z) in zip(wires,pins):
    rod(nm.replace('Wire','Pin'),'steel',(x,y,z),(x,y,z+24),3.3,.6,'Tuning pins')
for n,row,z,h in [('Bass_tail',runs[:SINGLES],876,14),('Bass_bridge',runs[SINGLES:WOUND],876,14),
                  ('Treble_bridge',runs[WOUND:],855,13)]:
    bridge_line=[(p[0],p[1]) for _,p,_ in row]
    pts=offset(bridge_line,12)+offset(bridge_line,-12)[::-1]
    slab(n,'wood',pts,z,h,1,'Bridge caps')
