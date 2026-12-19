import subprocess,pathlib,shutil,sys
# usage: hostile_setext.py <binary> <mode: old|new> <workdir>
# Planted 2026-12-16 late BEFORE the fix: mode=old shows the misses firsthand.
# Design: baseline carries setext L1/L2, multiline, single -/=, 3-space and
# trailing-space underlines, front-matter shape, table with pipes, thematic
# breaks after blanks, list items, fenced setext shape. Ledger derived by the
# binary under test from the clean fixture only (its `contexts` output).
BIN=pathlib.Path(sys.argv[1]).resolve(); MODE=sys.argv[2]; W=pathlib.Path(sys.argv[3])
REFS={'census':'refs/census-cost-follows-entries.md','readings':'refs/five-readings-that-lie.md','homelab':'refs/homelab-2026-12-12/homelab-readings-reference.md'}
def fixture(d):
 if d.exists(): shutil.rmtree(d)
 (d/'refs/homelab-2026-12-12').mkdir(parents=True); (d/'src').mkdir()
 (d/REFS['census']).write_text("Top title\n=========\nMeasured 1 2 3 35.674 and ext4. Claim alpha 35.674 seconds. Spare 262 entries here.\n\nVerified\n--------\n\nCaveats\n-------\nLicence: MIT. Agent Embassy.\n")
 (d/REFS['readings']).write_text("# Readings\nReadings 7. Claim beta.\n\nMulti\nline heading\n===\n\nSolo dash\n-\n\nSingle equals\n=\n\nIndented\n   ---\n\nTrailing\n---   \n\n---\n\n- list item\n- other item\n\n| A | B |\n|---|---|\n| x | y |\n\nText before break.\n\n***\n")
 (d/REFS['homelab']).write_text("---\ntitle: Homelab\nauthor: Embassy\n---\nHomelab 8. Claim gamma. The operator's note stands.\n\nNotes\n-----\nPlain prose stays.\n\n```\nFenced words\n-----\n```\n")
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
FILL=' '.join(['filler']*60)
def srow(r): return next(x for x in r if x[0]=='HEADING' and 'Verified --------' in x[2])
# (name, expected_old, expected_new, mutation); old=None = setext row absent there
CASES=[
 ('clean','pass','pass',lambda d:None),
 ('setext_l2_rename','pass','refuse',lambda d:rep(d,'Verified','Warnings')),
 ('setext_l1_rename','pass','refuse',lambda d:rep(d,'Top title','Other title')),
 ('setext_level_change','pass','refuse',lambda d:rep(d,'=========','---------')),
 ('setext_label_swap','pass','refuse',lambda d:(rep(d,'Verified','TMP'),rep(d,'Caveats','Verified'),rep(d,'TMP','Caveats'))),
 ('setext_relocated_across_numeric_same_sequence','pass','refuse',lambda d:(rep(d,'Verified\n--------\n\n',''),rep(d,'Measured','Verified\n--------\nMeasured'))),
 ('setext_added','pass','refuse',lambda d:app(d,'\nExtra\n-----\n')),
 ('setext_removed','pass','refuse',lambda d:rep(d,'Caveats\n-------\n','')),
 ('setext_multiline_first_line_rename','pass','refuse',lambda d:rep(d,'Multi\n','Other\n','readings')),
 ('setext_multiline_second_line_rename','pass','refuse',lambda d:rep(d,'line heading','line warning','readings')),
 ('setext_single_dash_rename','pass','refuse',lambda d:rep(d,'Solo dash','Solo warning','readings')),
 ('setext_single_equals_rename','pass','refuse',lambda d:rep(d,'Single equals','Single warning','readings')),
 ('setext_indented3_underline_rename','pass','refuse',lambda d:rep(d,'Indented','Shifted','readings')),
 ('setext_trailing_space_underline_rename','pass','refuse',lambda d:rep(d,'Trailing','Shifted','readings')),
 ('setext_underline_length_change_exact','pass','refuse',lambda d:rep(d,'Notes\n-----','Notes\n---','homelab')),
 ('unclosed_fence_swallows_setext','pass','refuse',lambda d:rep(d,'Notes\n-----','```\nNotes\n-----','homelab')),
 ('front_matter_last_lines_overpinned_sensitivity','pass','refuse',lambda d:rep(d,'title: Homelab','title: Other','homelab')),
 ('atx_to_setext_control','refuse','refuse',lambda d:rep(d,'# Readings','Readings\n===','readings')),
 ('setext_to_atx_control','refuse','refuse',lambda d:rep(d,'Notes\n-----','## Notes','homelab')),
 ('thematic_dashes_after_blank_to_stars','pass','pass',lambda d:rep(d,'\n---\n\n- list','\n***\n\n- list','readings')),
 ('spaced_thematic_break','pass','pass',lambda d:rep(d,'***\n','- - -\n','readings')),
 ('table_pipes_cell_edit_free','pass','pass',lambda d:rep(d,'| x | y |','| z | y |','readings')),
 ('list_item_rename_free','pass','pass',lambda d:rep(d,'- list item','- renamed item','readings')),
 ('fenced_setext_shape_free','pass','pass',lambda d:rep(d,'Fenced words','Other words','homelab')),
 ('mixed_underline_not_setext','pass','pass',lambda d:app(d,'\nLoose words\n--- x\n','readings')),
 ('indented4_underline_not_setext','pass','pass',lambda d:app(d,'\nCodeish words\n    ---\n','readings')),
 ('blockquote_setext_limit','pass','pass',lambda d:app(d,'\n> Quoted\n> ---\n','readings')),
 ('list_line_underline_boundary','pass','pass',lambda d:app(d,'\n- Listed\n---\n','readings')),
 ('tab_led_text_limit','pass','pass',lambda d:app(d,'\n\tTabbed\n---\n','readings')),
 ('multiline_indented4_continuation_limit','pass','pass',lambda d:app(d,'\nFirst line\n    second line\n===\n','readings')),
 ('nonnumeric_prose_swap_limit','pass','pass',lambda d:rep(d,'Plain prose stays.','Entirely different plain prose.','homelab')),
 ('distant_negation_limit','pass','pass',lambda d:rep(d,'Claim beta',f'Don\u2019t believe this. {FILL} Claim beta','readings')),
 ('setext_row_missing',None,'refuse',lambda d:led(d,lambda r:r.remove(srow(r)))),
 ('setext_row_bad_anchor',None,'refuse',lambda d:led(d,lambda r:srow(r).__setitem__(2,'1:0:Verified --------'))),
 ('setext_rows_census_omitted',None,'refuse',lambda d:led(d,lambda r:r.__init__([x for x in r if not (x[0]=='HEADING' and x[1]=='census')]))),
]
fails=0; ran=0
for name,eo,en,fn in CASES:
 exp=eo if MODE=='old' else en
 if exp is None: print(f"skip {name} (no setext row in {MODE})"); continue
 ran+=1; d=fixture(W/name); fn(d)
 p=subprocess.run([str(BIN),'check',str(d/'refs'),str(d/'ledger.tsv'),str(d/'src')],capture_output=True,text=True)
 got='pass' if p.returncode==0 else 'refuse' if p.returncode==3 else f'exit{p.returncode}'
 ok=got==exp; fails+=not ok
 detail=' | '.join((p.stdout+p.stderr).strip().splitlines()[:3])[:240]
 print(f"{'ok ' if ok else 'FAIL'} {name} expect={exp} got={got} :: {detail}")
print(f"mode={MODE} cases_run={ran} fails={fails}")
sys.exit(1 if fails else 0)
