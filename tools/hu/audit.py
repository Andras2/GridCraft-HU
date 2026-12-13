import re, json, pathlib, collections, sys
root=pathlib.Path(sys.argv[1] if len(sys.argv)>1 else ".").resolve(); ui=root/'crates/ui-egui/src'; cat=ui/'i18n'
s=r'"(?:\\.|[^"\\])*"'; dec=json.loads
pair=re.compile(r'('+s+r')\s*=>\s*('+s+r')'); tup=re.compile(r'\(\s*('+s+r')\s*,\s*('+s+r')\s*\)');
def pairs(text,pat): return [(dec(a),dec(b)) for a,b in pat.findall(text)]
def txt(p): return p.read_text(encoding='utf-8-sig')
hu_pairs=pairs(txt(cat/'hu.rs'),pair); hu=dict(hu_pairs); others=set().union(*(dict(pairs(txt(p),pair)) for p in cat.glob('*.rs') if p.stem!='hu' and not p.stem.endswith('_functions')))
print('ui',len(hu_pairs),len(hu),'others',len(others),'missing',sorted(others-hu.keys()),'equal',[(k,v) for k,v in hu.items() if k==v]); print('duplicate', [k for k,n in collections.Counter(k for k,v in hu_pairs).items() if n>1]); print('placeholder mismatch',[(k,v) for k,v in hu.items() if collections.Counter(re.findall(r'\{\w+\}',k))!=collections.Counter(re.findall(r'\{\w+\}',v))]);
helptext=txt(cat/'hu_functions.rs'); ds,ags=helptext.split('const ARGUMENTS:',1); desc=dict(pairs(ds,tup)); args=dict(pairs(ags.split('#[cfg(test)]')[0],tup)); aliases=dict(pairs(txt(root/'crates/formula/src/input/hu.rs'),tup));
fn={};
for p in (root/'crates/functions/src').rglob('*.rs'):
 if p.name=="lift.rs": continue
 for m in re.finditer(r'\bf!\(\s*(?:volatile;\s*)?('+s+r')',txt(p)):
  literals=re.findall(s,txt(p)[m.end():])[:2]; name=dec(m[1]); sig,d=map(dec,literals); fn[name]=(sig,d)
special=txt(root/'crates/engine/src/cmd/formulas.rs').split('let specials:',1)[1].split('for (n, c, sig, d)',1)[0]
for m in re.finditer(r'\(\s*('+s+r')\s*,\s*('+s+r')\s*,\s*('+s+r')\s*,\s*('+s+r')\s*,?\s*\)',special):
 n,c,si,d=map(dec,m.groups()); fn.setdefault(n,(si,d))
needed_d={d for sig,d in fn.values()}; needed_a={re.sub(r'\d+$','',a.strip('[]')) for sig,d in fn.values() for a in sig.partition('(')[2].removesuffix(')').split(', ') if a and a.strip('[]')!='...'}
param=txt(root/'crates/functions/src/params.rs').split('const HELP:',1)[1].split('pub fn describe',1)[0]; pd=pairs(param,tup); needed_p={v for k,v in pd};
print('functions',len(fn),'descs',len(needed_d),len(needed_d&desc.keys()),'args',len(needed_a),len(needed_a&args.keys()),'param help',len(pd),len(needed_p),len(needed_p&desc.keys()),'help table',len(desc),len(args),'aliases',len(aliases),len(fn.keys()&aliases.keys())); print('missing descriptions',needed_d-desc.keys(),'missing args',needed_a-args.keys(),'missing param',needed_p-desc.keys()); print('unmapped',sorted(fn.keys()-aliases.keys())); print('unused alias',sorted(aliases.keys()-fn.keys())); print('alias same',[(k,v) for k,v in aliases.items() if k==v]); print('alias collisions',[ (v,n) for v,n in collections.Counter(aliases.values()).items() if n>1]);
missing=[]; hits=[]; raw=[]
call=re.compile(r'\.(tr|tr_fill|tr_tab|tr_error)\(\s*('+s+r')|\btr_ui\(\s*\w+\s*,\s*('+s+r')')
raw_re=re.compile(r'\b(?:label|button|small_button|heading|hint_text|on_hover_text|selected_text|from_label|RichText::new|Window::new|Button::new)\(\s*('+s+r')|\b(?:checkbox|radio|selectable_label)\(\s*[^,\n]+,\s*('+s+r')')
for p in sorted(ui.rglob('*.rs')):
 if cat in p.parents or p.name=='i18n.rs' or p.name=='tests.rs' or 'tests' in p.parts: continue
 t=txt(p).split('#[cfg(test)]\nmod tests')[0]; rel=str(p.relative_to(root))
 for m in call.finditer(t):
  k=dec(m[2] or m[3]); exists=k in hu or (m[1]=='tr_tab' and 'Tab|'+k in hu); hits.append((k,exists));
  if not exists: missing.append((rel,t.count('\n',0,m.start())+1,k))
 for m in raw_re.finditer(t):
  k=dec(m[1] or m[2]);
  if re.search('[a-zA-Z]{2}',k):raw.append((rel,t.count('\n',0,m.start())+1,k,k in hu))
print('calls',len(hits),len(set(k for k,e in hits)), 'missing',len(missing)); print(*missing,sep='\n');print('raw',len(raw));print(*raw,sep='\n')

print("Detailed argument help present in actual UI translation table:", len(needed_p & hu.keys()), "/", len(needed_p))
print("Empty translations:", sum(not v.strip() for table in (hu,desc,args) for v in table.values()))

# CI: only measurable coverage, not an assertion of complete runtime localization.
failures = []
if others - hu.keys(): failures.append('missing reference UI keys')
if len(hu_pairs) != len(hu): failures.append('duplicate UI keys')
if any(collections.Counter(re.findall(r'\{\w+\}', k)) != collections.Counter(re.findall(r'\{\w+\}', v)) for k,v in hu.items()): failures.append('placeholder mismatch')
if needed_d-desc.keys() or needed_a-args.keys() or needed_p-desc.keys() or needed_p-hu.keys(): failures.append('missing function help')
if missing: failures.append('missing literal translation calls')
if any(not v.strip() for table in (hu,desc,args) for v in table.values()): failures.append('empty translation')
if len(aliases.values()) != len(set(aliases.values())): failures.append('alias collision')
if not fn or not others or not hits: failures.append('empty reference scan')
if failures:
    print('FAIL:', '; '.join(failures), file=sys.stderr)
    sys.exit(1)
print('PASS: static Hungarian coverage checks')
