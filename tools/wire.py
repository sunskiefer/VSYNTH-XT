"""The line art behind the pages -> art/wire.z: Zerosize Audio's 3D model of the V-Synth XT (crates/plugin/assets/xt_cad.glb of the original) from its editor's own camera places.
usage: gcc -O3 -o /tmp/wire tools/wire.c -lm; python3 tools/wire.py <the original's crates/plugin>"""
import os,sys
import json,struct,zlib,math,subprocess,re,numpy as np
from PIL import Image
S=17.2; R=sys.argv[1]+'/'; b=open(R+'assets/xt_cad.glb','rb').read(); n=struct.unpack('<I',b[12:16])[0]; d=json.loads(b[20:20+n]); B=b[28+n:]
def acc(i):
    a=d['accessors'][i]; v=d['bufferViews'][a['bufferView']]; o=v.get('byteOffset',0)+a.get('byteOffset',0); t={5126:'<f4',5123:'<u2',5125:'<u4'}[a['componentType']]; k=3 if a['type']=='VEC3' else 1; return np.frombuffer(B,t,a['count']*k,o).reshape(-1,k)
M=[]
for nd in d['nodes']:
    if 'mesh' in nd:
        p=d['meshes'][nd['mesh']]['primitives'][0]; P=acc(p['attributes']['POSITION']).astype(float); I=acc(p['indices']).ravel().astype(int) if 'indices' in p else np.arange(len(P)); M.append((nd.get('name',''),P,I.reshape(-1,3)))
A=np.concatenate([m[1] for m in M]); c=(A.min(0)+A.max(0))/2
noocc={'lcd_glass','front_leds_off','pill_rims_lit','front_led_midi_lit'}; noedge={'front_leds_off','rear_upper_plate'}
prim={'chassis_body','chrome_handles','front_faceplate','front_silver_rails','top_silver_deck','side_cheeks','rack_ears','lcd_bezel','lcd_glass','lcd_screen'}; ctl={'knobs_black','knob_pointers','pill_buttons','front_xlr_body','front_pccard_slot','front_power_switch','front_phones_jack'}
tri=[];lit=[];cr=[];sil=[]
for name,P,I in M:
    Q=(P-c)*S; T=Q[I]
    if name in('pill_rims_lit','front_led_midi_lit'): lit.append(T); continue
    if name not in noocc: tri.append(T)
    if name in noedge: continue
    q=np.round(P*1e5).astype(np.int64); u,inv=np.unique(q,axis=0,return_inverse=True); inv=inv.ravel(); w=inv[I]; ok=(w[:,0]!=w[:,1])&(w[:,1]!=w[:,2])&(w[:,2]!=w[:,0]); w=w[ok]; t=T[ok]; N=np.cross(t[:,1]-t[:,0],t[:,2]-t[:,0]); L=np.linalg.norm(N,axis=1); g=L>1e-12; w=w[g]; N=N[g]/L[g,None]; pos=np.zeros((len(u),3)); pos[inv]=Q
    al,th=(0.216,18) if name in prim else (0.264,22) if name in ctl else (0.132,24); E={}
    for f in range(len(w)):
        for a,bb in((0,1),(1,2),(2,0)):
            k=tuple(sorted((w[f,a],w[f,bb]))); E.setdefault(k,[]).append(f)
    for (a,bb),fs in E.items():
        if len(fs)!=2: cr.append((*pos[a],*pos[bb],al)); continue
        dt=N[fs[0]]@N[fs[1]]
        if dt<=math.cos(math.radians(th)): cr.append((*pos[a],*pos[bb],al))
        elif dt<0.9997: sil.append((*pos[a],*pos[bb],*N[fs[0]],*N[fs[1]],al))
tri=np.concatenate(tri); lit=np.concatenate(lit); cr=np.array(cr); sil=np.array(sil); print(len(tri),len(cr),len(sil),len(lit))
V={'Home':((9.8,7.6,22.8),(0,-.1,0),-.18),'Patches':((3.2,4.6,12.8),(.42,-.22,.88),0),'Osc':((6.4,4.8,9.6),(2.38,.98,.36),0),'Filter':((5.4,4,9.8),(2.38,.61,.55),0),'Amp':((-6.8,4.6,10.2),(-2.35,.72,.48),0),'Fx':((-5.8,3.6,-13.2),(-.82,-.88,-1.48),0),'Matrix':((-6,5.2,10.6),(-2.12,-.12,.82),0)}
FOV=20.0
W,H=2560,1256; out=[]; sheet=Image.new('RGB',(1280,5*314+16),'#777')
for i,(vn,(eye,at,yaw)) in enumerate(V.items()):
    e,a=np.array(eye,float),np.array(at,float); z=e-a; z/=np.linalg.norm(z); x=np.cross([0,1,0],z); x/=np.linalg.norm(x); y=np.cross(z,x); Rm=np.array([x,y,z]); cy,sy=math.cos(yaw),math.sin(yaw); Y=np.array([[cy,0,sy],[0,1,0],[-sy,0,cy]]); f=1/math.tan(math.radians(FOV)/2)
    def pr(p): q=(p@Y.T-e)@Rm.T; zz=-q[...,2]; return np.stack([W/2+f*q[...,0]/zz*H/2,H/2-f*q[...,1]/zz*H/2,zz],-1)
    s=sil; mid=(s[:,:3]+s[:,3:6])/2@Y.T-e; da=np.einsum('ij,ij->i',s[:,6:9]@Y.T,mid); db=np.einsum('ij,ij->i',s[:,9:12]@Y.T,mid); s=s[da*db<0]
    ed=np.concatenate([cr,np.c_[s[:,:6],s[:,12]]]); pe=np.c_[pr(ed[:,:3]),pr(ed[:,3:6]),ed[:,6]]
    with open('/tmp/w.bin','wb') as o:
        for arr in(pr(tri).reshape(-1,9),pr(lit).reshape(-1,9),pe): o.write(struct.pack('<I',len(arr))); o.write(arr.astype('<f4').tobytes())
    subprocess.check_call(['/tmp/wire','/tmp/w.bin','/tmp/w.out']); r=open('/tmp/w.out','rb').read(); out.append(r)
    ln,lp=[np.frombuffer(r,np.uint8,1280*628,o).reshape(628,1280)/255. for o in(0,1280*628)]; g,k,o_=[np.array(v,float) for v in((10,10,10),(0xed,0xed,0xed),(0xff,0x5a,0x1f))]; im=g+(k-g)*(ln*.26)[...,None]; im=im+(o_-im)*(lp*.6)[...,None]
    sheet.paste(Image.fromarray(im.astype(np.uint8)).resize((636,312)),(i%2*644,i//2*316))
z=[(lambda c:c.compress(r)+c.flush())(zlib.compressobj(9,8,-15)) for r in out]; open(''+os.path.dirname(os.path.dirname(os.path.abspath(__file__)))+'/art/wire.z','wb').write(b''.join(struct.pack('<I',len(q)) for q in z)+b''.join(z)); sheet.save('/tmp/wire.png'); print(sum(map(len,z)))
