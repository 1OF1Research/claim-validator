import subprocess,pathlib,shutil,sys
# usage: hostile.py <binary> <mode: old|new> <workdir>
# Planted 2026-12-16 BEFORE the fix: mode=old shows the misses firsthand.
BIN=pathlib.Path(sys.argv[1]).resolve(); MODE=sys.argv[2]; W=pathlib.Path(sys.argv[3])
REFS={'census':'refs/census-cost-follows-entries.md','readings':'refs/five-readings-that-lie.md','homelab':'refs/homelab-2026-12-12/homelab-readings-reference.md'}
def fixture(d):
 if d.exists(): shutil.rmtree(d)
 (d/'refs/homelab-2026-12-12').mkdir(parents=True); (d/'src').mkdir()
 (d/REFS['census']).write_text("## Verified\nMeasured 1 2 3 35.674 and ext4. Claim alpha 35.674 seconds. Spare 262 entries here.\n```\n# fenced comment, not a heading\n```\n## Caveats\nLicence: MIT. Agent Embassy.\n")
 (d/REFS['readings']).write_text("# Readings\nReadings 7. Claim beta.\n")
 (d/REFS['homelab']).write_text("# Homelab\nHomelab 8. Claim gamma. The operator's note stands.\nNotes\n-----\nPlain prose stays.\n")
 (d/'src/source.md').write_text("needle-one\n")
 toks=[('census','1',1),('census','2',1),('census','3',1),('census','35.674',2),('census','262',1),('readings','7',1),('homelab','8',1)]
 rows=[['TOKEN',f,v,'source.md','2026-12-10','scope','needle-one'] for f,v,n in toks]
 rows+=[['COUNT',f,v,'-','2026-12-15',f'count={n}','-'] for f,v,n in toks]
 rows+=[['CLAIM',f,v,'source.md','2026-12-11T15:34Z','scope','needle-one'] for f,v in [('census','Claim alpha 35.674 seconds'),('readings','Claim beta'),('homelab','Claim gamma'),('homelab',"The operator's note stands")]]
 rows.append(['FORBID','*','all Linux machines','-','2026-12-13T01:02:03Z','OVERSCOPE:x','-'])
 led='\n'.join('\t'.join(r) for r in rows)+'\n'
 led+=subprocess.run([str(BIN),'contexts',str(d/'refs')],capture_output=True,text=True,check=True).stdout
 (d/'ledger.tsv').write_text(led); return d
def app(d,t,f='census'):
 p=d/REFS[f]; p.write_text(p.read_text()+t)
def rep(d,old,new,f='census'):
 p=d/REFS[f]; t=p.read_text(); assert old in t,(old,t); p.write_text(t.replace(old,new,1))
def led(d,fn):
 p=d/'ledger.tsv'; r=[l.split('\t') for l in p.read_text().splitlines()]; fn(r); p.write_text('\n'.join('\t'.join(x) for x in r)+'\n')
FILL=' '.join(['filler']*60)  # >240 chars
def neg(ch): return lambda d: rep(d,'Claim beta',f'Don{ch}t believe this: Claim beta','readings')
# (name, expected_old, expected_new, mutation); old=None = HEADING kind does not exist there
CASES=[
 ('clean','pass','pass',lambda d:None),
 ('curly_U2019','pass','refuse',neg('\u2019')),
 ('left_single_U2018','pass','refuse',neg('\u2018')),
 ('modifier_U02BC','pass','refuse',neg('\u02bc')),
 ('prime_U2032','pass','refuse',neg('\u2032')),
 ('fullwidth_UFF07','pass','refuse',neg('\uff07')),
 ('backtick_U0060','pass','refuse',neg('\u0060')),
 ('acute_U00B4','pass','refuse',neg('\u00b4')),
 ('straight_dont_control','refuse','refuse',neg("'")),
 ('curly_distant_beyond_240','pass','pass',lambda d:rep(d,'Claim beta',f'Don\u2019t believe this. {FILL} Claim beta','readings')),
 ('curly_inside_claim_exactness','refuse','refuse',lambda d:rep(d,"operator's",'operator\u2019s','homelab')),
 ('honest_curly_prose_near_claim','pass','pass',lambda d:rep(d,'Claim beta','The operator\u2019s note: Claim beta','readings')),
 ('heading_label_swap','pass','refuse',lambda d:(rep(d,'## Verified','## TMP'),rep(d,'## Caveats','## Verified'),rep(d,'## TMP','## Caveats'))),
 ('heading_relocated_across_numeric_same_sequence','pass','refuse',lambda d:(rep(d,'## Caveats\n',''),rep(d,'Measured','## Caveats\nMeasured'))),
 ('heading_level_change','pass','refuse',lambda d:rep(d,'## Caveats','### Caveats')),
 ('heading_added','pass','refuse',lambda d:app(d,'## Extra\n')),
 ('heading_removed','pass','refuse',lambda d:rep(d,'## Caveats\n','')),
 ('heading_indented_4_spaces','pass','refuse',lambda d:rep(d,'## Verified','    ## Verified')),
 ('unclosed_fence_swallows_heading','pass','refuse',lambda d:rep(d,'## Caveats','```\n## Caveats')),
 ('fenced_comment_edit_free','pass','pass',lambda d:rep(d,'# fenced comment, not a heading','# other fenced words')),
 ('setext_heading_rename_limit','pass','pass',lambda d:rep(d,'Notes\n-----','Warnings\n-----','homelab')),
 ('nonnumeric_prose_swap_limit','pass','pass',lambda d:rep(d,'Plain prose stays.','Entirely different plain prose.','homelab')),
 ('heading_row_missing',None,'refuse',lambda d:led(d,lambda r:r.remove(next(x for x in r if x[0]=='HEADING')))),
 ('heading_row_extra_99',None,'refuse',lambda d:led(d,lambda r:r.append(['HEADING','census','99:3:## Caveats','-','2026-12-16','count=1','-']))),
 ('heading_row_same_index_other',None,'refuse',lambda d:led(d,lambda r:r.append(['HEADING','census','0:0:## Invented','-','2026-12-16','count=1','-']))),
 ('heading_row_leading_zero',None,'refuse',lambda d:led(d,lambda r:next(x for x in r if x[0]=='HEADING' and x[2].startswith('1:')).__setitem__(2,'01:'+next(x for x in r if x[0]=='HEADING' and x[2].startswith('1:'))[2][2:]))),
 ('heading_row_bad_anchor',None,'refuse',lambda d:led(d,lambda r:next(x for x in r if x[0]=='HEADING' and 'Caveats' in x[2]).__setitem__(2,'1:0:## Caveats'))),
 ('heading_row_count2',None,'refuse',lambda d:led(d,lambda r:next(x for x in r if x[0]=='HEADING').__setitem__(5,'count=2'))),
]
fails=0; ran=0
for name,eo,en,fn in CASES:
 exp=eo if MODE=='old' else en
 if exp is None: print(f"skip {name} (no HEADING kind in {MODE})"); continue
 ran+=1; d=fixture(W/name); fn(d)
 p=subprocess.run([str(BIN),'check',str(d/'refs'),str(d/'ledger.tsv'),str(d/'src')],capture_output=True,text=True)
 got='pass' if p.returncode==0 else 'refuse' if p.returncode==3 else f'exit{p.returncode}'
 ok=got==exp; fails+=not ok
 detail=' | '.join((p.stdout+p.stderr).strip().splitlines()[:3])[:220]
 print(f"{'ok ' if ok else 'FAIL'} {name} expect={exp} got={got} :: {detail}")
print(f"mode={MODE} cases_run={ran} fails={fails}")
sys.exit(1 if fails else 0)
