import json,re
vals={}
for l in open('docs/worker-notes/tmp/fill.log',errors='replace'):
    if l.startswith('FILL\t'):
        _,n,v=l.rstrip('\n').split('\t',2); vals[n]=json.loads(v)
s=open('README.md').read()
parts=s.split('\n### `')
out=[parts[0]]
for p in parts[1:]:
    n=p.split('`',1)[0]
    if n in vals:
        txt=vals[n]
        ind='\n'.join('  '+x if x else x for x in txt.split('\n'))
        assert '  TODO' in p
        p=p.replace('  TODO',ind,1)
    out.append(p)
s='\n### `'.join(out)
dp=vals['t_dew_point_from_rel_hum']
s=s.replace('```text\nTODO\n```','```text\ndew point: %s degC\n```'%dp,1)
s=s.replace('```text\nTODO\n```','```text\nOutOfRange rel_hum\n```',1)
open('README.md','w').write(s)
