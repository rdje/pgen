"""growth.py PROBE [N]: refused nested forms whose time grows with each level (N levels, 10 s limit)"""
import subprocess,time,sys,os,itertools
from concurrent.futures import ThreadPoolExecutor
ROOT=os.path.abspath(os.path.join(os.path.dirname(__file__),'../../../../..'))+'/'; G=ROOT+'rust/target/regex_nesting_growth/'; P=os.path.abspath(sys.argv[1]); N=int(sys.argv[2]) if len(sys.argv)>2 else 20
W=G+'%d/'%os.getpid(); os.makedirs(W)
U=['(','(?:','(?>','(*atomic:','(?=','(?!','(?<=','(?<!','(?*','(?<*','(*pla:','(*plb:','(*napla:','(*naplb:','(*scs:(1)','(*sr:','(?|','(?i:','(?x:','(?^:','(?(1)','(?(<n>)','(?(R)','(?(VERSION>=10)','(?(DEFINE)','(?(?=a)','(?(?!a)','(?(?<=a)','(?(*plb:a)','(?(*pla:a)','(?(?C1)(?=a)','(?(?=','(?(*plb:',"(?<n>","(?P<n>","(?'n'",'(?[','(?x)(','(?n)(','(?J)(','((?i)','(?#c)(','(a|','(|','(a(?x) ','(\\Qa\\E','([a]','(a*','(a{1,2}']
C=[(')','missing',-1),(')','extra',1),(')*','missing',-1),(')*','extra',1),('|b)','missing',-1),('|b|c)','same',0),(')','bad',0)]
jobs=[]
for u in U:
    for c,k,d in C:
        if u=='(?[': close=c.replace(')','])')
        elif u in('(?(?=','(?(*plb:'): close='))'+c[1:] if c[0]==')' else c
        else: close=c
        body='a' if k!='bad' else 'a**\\g{zz}'
        for pre in ('','(?<n>(a))' if 'n' not in u[:4] else ''):
            t=pre+u*N+body+close*(N+d)
            if (pre or '(1)' not in u): jobs.append((u,close,k,bool(pre),t))
jobs=list({j[4]:j for j in jobs}.values())
def run(a):
    i,(j,prof)=a; f=W+str(i); open(f,'w').write(j[4]); s=time.time()
    try: r=subprocess.run([P,'--parse','regex',f,'--profile',prof],capture_output=True,text=True,timeout=10); o='no' if r.returncode else 'ok'
    except subprocess.TimeoutExpired: o='T/O'
    return j,prof,o,time.time()-s
slow=[]
with ThreadPoolExecutor(4) as ex:
    for j,prof,o,t in ex.map(run,enumerate(itertools.product(jobs,('regex_default','relaxed')))):
        if t>0.5: slow.append((prof,j[0],j[1],j[2],j[3],o,round(t,2))); print(slow[-1],flush=True)
print('forms',len(jobs),'x2 profiles, levels',N,'slow',len(slow))
