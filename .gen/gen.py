import re, sys, json

H = open('capi/generated/ricemath_psychro.h').read()
fns = []
for m in re.finditer(r'^int32_t rm_psychro_(\w+?)_ip\((.*?)\);', H, re.M):
    name, args = m.group(1), m.group(2)
    ins = []
    outs = []
    for a in args.split(','):
        a = a.strip().split()[-1]
        if a.startswith('*out_'):
            outs.append(a[5:])
        else:
            ins.append(a)
    fns.append((name, ins, outs))
V = {'t_dry_bulb': (70.0, 50.0), 'rel_hum': (0.5, 0.3), 'pressure': (14.696, 12.0),
     't_dew_point': (50.0, 40.0), 't_wet_bulb': (60.0, 45.0), 'hum_ratio': (0.01, 0.005),
     'enthalpy': (30.0, 20.0), 'specific_hum': (0.01, 0.005), 'vap_pres': (0.3, 0.2),
     'altitude': (1000.0, 3000.0), 'station_pressure': (14.0, 12.0),
     'sea_level_pressure': (14.696, 14.5), 'volume': (13.5, 13.0),
     't_rankine': (530.0, 500.0), 't_fahrenheit': (70.0, 40.0)}
json.dump({'fns': fns, 'V': V}, open('.gen/fns.json', 'w'))
r = ('use ricemath_psychro::ip;\n'
     'fn p(n: &str, s: usize, v: &[f64]) {\n'
     '    let h: Vec<String> = v.iter().map(|x| format!("{:016x}", x.to_bits())).collect();\n'
     '    println!("{} {} {}", n, s, h.join(" "));\n}\n'
     'fn main() {\n')
for name, ins, outs in fns:
    for s in (0, 1):
        a = ', '.join(repr(V[i][s]) for i in ins)
        if name.startswith('calc_from'):
            vals = ','.join('m.' + o for o in outs)
            r += '    let m = ip::%s(%s).unwrap();\n    p("%s", %d, &[%s]);\n' % (name, a, name, s, vals)
        else:
            r += '    let m = ip::%s(%s).unwrap();\n    p("%s", %d, &[m]);\n' % (name, a, name, s)
r += '}\n'
open('.gen/src/main.rs', 'w').write(r)
