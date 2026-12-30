import numpy as np

def thinned(tri,part,eye,fixed,size):
    """Join corners that are closer than a pixel of a 4160 pixel picture. Small
    fittings then need fewer triangles. The lid and the lacquer stay exact.
    Corners at one place stay together, so that no cracks open."""
    p=tri.reshape(-1,3);q=p@eye[:,:3].T+eye[:,3]
    key=np.stack([q[:,0]/q[:,2]/size,q[:,1]/q[:,2]/size,p@(0,1.,1.)/.004,np.repeat(part,3)],1)
    key=np.round(key).astype(np.int32)
    raw=np.ascontiguousarray(key).view('V16').ravel()
    # A corner of a surface that stays exact comes first in its cell.
    fixed=np.repeat(fixed,3);order=np.argsort(~fixed,kind='stable')
    _,first,back=np.unique(raw[order],return_index=True,return_inverse=True)
    out=p.copy();to=np.empty(len(p),np.int64);to[order]=order[first[back.reshape(-1)]]
    out[~fixed]=p[to[~fixed]]
    return out.reshape(-1,3,3)
