// Replay the independent derivative table through the public native bindings.
import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {execFileSync} from 'node:child_process';

const header = readFileSync('capi/generated/ricemath_psychro_uncertain.h', 'utf8');
const inventory = new Map([...header.matchAll(/\/\* (\w+): (\d+) inputs \(([^)]+)\); (\d+) outputs \(([^)]+)\)/g)]
  .map(m => [m[1], {n: +m[2], inputs: m[3].split(', '), m: +m[4], outputs: m[5].split(', ')}]));
const rows = readFileSync('tests/data/uncertain_reference.tsv', 'utf8').trim().split('\n').slice(1)
  .map(line => {const [unit, name, output, inputs, gradient] = line.split('\t');
    return {unit, name, output, values: inputs.split(',').map(Number), gradient: gradient.split(',').map(Number)};});
const close = (a,b,t=1e-9) => assert.ok(Math.abs(a-b) <= t*Math.max(Math.abs(b),1e-9), `${a} != ${b}`);
function run(language, cases) {
  const input = cases.map(c => {
    const e = inventory.get(c.name);
    const pad = (a,n) => [...a,...Array(n-a.length).fill(0)].map(v=>language==='cobol'?v.toFixed(20):String(v)).join(' ');
    let corr = c.corr ?? [1,0,0,0,1,0,0,0,1];
    if(language==='fortran' && c.corr) {
      corr=Array(9).fill(0);
      for(let i=0;i<e.n;i++) for(let j=0;j<e.n;j++) corr[j*3+i]=c.corr[i*e.n+j];
    }
    return [`psychro_${c.name}_${c.unit}${c.width===32?'_f32':''} ${e.n} ${e.m} ${c.width??64} ${c.corr?1:0}`,
      pad(c.values,3),pad(c.sd??c.values.map(()=>0.01),3),corr.join(' ')].join('\n');
  }).join('\n')+'\n\n';
  const lines = execFileSync(`target/native-uncertain/${language==='ada'?'ada-driver':language}`, {input, encoding:'utf8', maxBuffer:16*1024*1024})
    .replaceAll('\0','').trim().split('\n');
  let pos = 0;
  return cases.map(c => {
    const code = Number(lines[pos++].trim());
    if(code) return {code,text:lines[pos++].trim()};
    const e = inventory.get(c.name), result = [];
    for(let j=0;j<e.m;j++) {
      const nums = lines[pos++].trim().split(/\s+/).map(Number), text=lines[pos++].trim();
      const [value,sd,note] = nums;
      const plain = language!=='cobol'?nums[3]:value;
      const gradient=nums.slice(language!=='cobol'?4:3);
      if(note%256!==2) assert.equal(value,plain,'nominal result must match plain result');
      if(note) assert.match(text,/near_limit|unavailable/);
      result.push({value,sd,note,gradient,text});
    }
    return {code,result};
  });
}
for(const language of ['fortran','cobol','ada']) {
  const selected = language==='ada'?rows.filter(r=>r.unit==='ip'||['sat_vap_pres','vap_pres_from_rel_hum','rel_hum_from_vap_pres','vap_pres_from_t_dew_point','hum_ratio_from_vap_pres','vap_pres_from_hum_ratio','hum_ratio_from_rel_hum','rel_hum_from_hum_ratio','hum_ratio_from_t_dew_point'].includes(r.name)):rows;
  const cases = [64,32].flatMap(width=>selected.map(r=>({...r,width,sd:r.values.map(v=>v===0?1e-4:1e-4*Math.abs(v))})));
  const results = run(language,cases);
  for(let i=0;i<cases.length;i++) {
    const c=cases[i], r=results[i]; assert.equal(r.code,0,`${language} ${c.name}`);
    const out=r.result[inventory.get(c.name).outputs.indexOf(c.output)];
    const expected=Math.hypot(...c.gradient.map((g,j)=>g*c.sd[j]));
    c.gradient.forEach((g,j)=> {
      const share=Math.abs(g*c.sd[j])/Math.max(expected,1e-300);
      const error=share>=1e-6?Math.abs((out.gradient[j]-g)/g):Math.abs(out.gradient[j]-g)*c.sd[j]/Math.max(expected,1e-300);
      assert.ok(error<=(c.width===32?1e-4:1e-9),`${language} ${c.name}: gradient ${j} error ${error}`);
    });
    close(out.sd,expected,c.width===32?1e-4:1e-9);
  }
  const base={name:'vap_pres_from_rel_hum',unit:'si',values:[25,0.5],sd:[0.1,0.01]};
  const edge=[base,{...base,sd:[0,0]}, {...base,values:[25,1],sd:[0,0.01]},
    {...base,sd:[-1,0]}, {...base,values:[25,2]},
    {...base,corr:[1,0.5,0.5,1,0,0,0,0,0]},
    {...base,corr:[1,2,2,1,0,0,0,0,0]},
    {name:'sat_vap_pres',unit:'si',values:[0.01],sd:[0.001]},
    {name:'hum_ratio_from_vap_pres',unit:'si',values:[0,101325],sd:[0.00001,0]}];
  const e=run(language,edge);
  assert.equal(e[1].result[0].sd,0);
  assert.ok(e[2].result[0].note%256===1);
  assert.equal(e[3].code%256,6);
  assert.match(e[3].text,/std_dev/);
  assert.equal(e[4].code%256,1);
  assert.equal(e[6].code%256,7);
  assert.equal(e[7].code,0);assert.equal(e[7].result[0].note%256,1);
  assert.equal(e[8].code,0);assert.equal(e[8].result[0].note%256,1);
  const g=e[5].result[0].gradient, sd=base.sd;
  close(e[5].result[0].sd,Math.sqrt((g[0]*sd[0])**2+(g[1]*sd[1])**2+g[0]*sd[0]*g[1]*sd[1]));
  if(language!=='cobol') {
    const narrow=run(language,[{...base,width:32}]);assert.equal(narrow[0].code,0);
    close(narrow[0].result[0].sd,e[0].result[0].sd,1e-4);
    assert.match(e[3].text,/std_dev/);
    assert.match(e[2].result[0].text,/rel_hum/);
  }
  const extra = run(language,[
    {name:'hum_ratio_from_t_wet_bulb',unit:'ip',values:[35.6,32.09,14.696],sd:[0.18,0.18,0]},
    {name:'calc_from_rel_hum',unit:'ip',values:[35.6,0.69,14.696],sd:[0,0,0]},
    {name:'standard_atm_pressure',unit:'ip',values:[1/6.8754e-6],sd:[0.01]},
  ]);
  assert.equal(extra[0].code%256,8,'jump must be an error for a scalar');
  assert.equal(extra[1].code,0);
  assert.equal(extra[1].result[1].note%256,2,'only wet bulb is unavailable');
  assert.ok(extra[1].result[0].note%256!==2);
  assert.equal(extra[2].code,0);
  if(language!=='cobol') assert.equal(extra[2].result[0].sd,0);
  else assert.ok(Number.isFinite(extra[2].result[0].sd));
  if(language==='fortran') {
    const invalid=run(language,[{...base,sd:[NaN,0]},{...base,sd:[Infinity,0]}]);
    invalid.forEach(r=>assert.equal(r.code%256,6));
  }
  const saturation=run(language,[{name:'sat_vap_pres',unit:'ip',values:[77],sd:[0]}])[0].result[0].value;
  const corner=run(language,[{name:'t_dew_point_from_vap_pres',unit:'ip',values:[77,saturation],
    sd:[0.1,0.01],corr:[1,0.9,0.9,1,0,0,0,0,0]}])[0];
  assert.equal(corner.code,0);
  const cg=corner.result[0].gradient;
  assert.equal(corner.result[0].note%256,1);
  close(corner.result[0].sd,Math.sqrt((cg[0]*0.1)**2+(cg[1]*0.01)**2+
    2*0.9*cg[0]*0.1*cg[1]*0.01));
  console.log(`${language}: ${cases.length} reference rows and uncertainty edge cases passed`);
}
