import subprocess,pathlib,shutil,sys
# usage: hostile_order.py <binary> <mode: old|new> <workdir>
# Planted 2026-12-17 BEFORE the fix: mode=old shows the miss firsthand.
# Named limit under test: prose ORDER inside a measured block. The
# current copy (the 2026-12-17 prose-swap closure) pins pinned prose
# as a multiset (PROSE rows: key + count), so reordering pinned
# sentences or lines inside one measured block keeps every key and
# count and passes unseen. Bounded rule under test (mode=new): a
# PROSEORDER sequence per file, one row per pinned-unit occurrence,
# "<canonical index>:<sig> :: <exact unit>", count=1, compared whole
# -- the same shape that closed the numeric reorder gap (ORDER beside
# CONTEXT). PROSE multiset rows stay as they are. Nothing else
# changes; no new vocabulary; prose in number-free blocks stays free.
BIN=pathlib.Path(sys.argv[1]).resolve(); MODE=sys.argv[2]; W=pathlib.Path(sys.argv[3])
REFS={'census':'refs/census-cost-follows-entries.md','readings':'refs/five-readings-that-lie.md','homelab':'refs/homelab-2026-12-12/homelab-readings-reference.md'}
def fixture(d):
 if d.exists(): shutil.rmtree(d)
 (d/'refs/homelab-2026-12-12').mkdir(parents=True); (d/'src').mkdir()
 (d/REFS['census']).write_text("## Verified\nMeasured 1 2 3 35.674 and ext4. Claim alpha 35.674 seconds. Spare 262 entries here.\n## Caveats\nLicence: MIT. Agent Embassy.\n")
 (d/REFS['readings']).write_text("# Readings\n\nReadings 7. Claim beta. The bound was generous. The operator agreed. The note stayed plain.\n\nPlain notes here. Wording stays free. Order stays loose.\n")
 (d/REFS['homelab']).write_text("# Homelab\n\nHomelab 8. Claim gamma.\nThe operator's note stands.\nA second plain line follows.\n")
 (d/'src/source.md').write_text("needle-one\n")
 toks=[('census','1',1),('census','2',1),('census','3',1),('census','35.674',2),('census','262',1),('readings','7',1),('homelab','8',1)]
 rows=[['TOKEN',f,v,'source.md','2026-12-10','scope','needle-one'] for f,v,n in toks]
 rows+=[['COUNT',f,v,'-','2026-12-15',f'count={n}','-'] for f,v,n in toks]
 rows+=[['CLAIM',f,v,'source.md','2026-12-11T15:34Z','scope','needle-one'] for f,v in [('census','Claim alpha 35.674 seconds'),('readings','Claim beta'),('homelab','Claim gamma'),('homelab',"The operator's note stands")]]
 rows.append(['FORBID','*','all Linux machines','-','2026-12-13T01:02:03Z','OVERSCOPE:x','-'])
 led='\n'.join('\t'.join(r) for r in rows)+'\n'
 led+=subprocess.run([str(BIN),'contexts',str(d/'refs')],capture_output=True,text=True,check=True).stdout
 (d/'ledger.tsv').write_text(led); return d
def rep(d,old,new,f='readings'):
 p=d/REFS[f]; t=p.read_text(); assert old in t,(old,t); p.write_text(t.replace(old,new,1))
CASES=[
 ('clean','pass','pass',lambda d:None),
 ('reorder_two_sentences_in_block','pass','refuse',lambda d:rep(d,'The bound was generous. The operator agreed.','The operator agreed. The bound was generous.')),
 ('rotate_three_sentences_in_block','pass','refuse',lambda d:rep(d,'The bound was generous. The operator agreed. The note stayed plain.','The operator agreed. The note stayed plain. The bound was generous.')),
 ('reorder_claim_sentence_in_block','pass','refuse',lambda d:rep(d,'Claim beta. The bound was generous.','The bound was generous. Claim beta.')),
 ('reorder_lines_in_block','pass','refuse',lambda d:rep(d,"The operator's note stands.\nA second plain line follows.","A second plain line follows.\nThe operator's note stands.",'homelab')),
 ('swap_first_and_last_sentences','pass','refuse',lambda d:(rep(d,'The note stayed plain.','The bound was generous.'),rep(d,'Claim beta. The bound was generous.','Claim beta. The note stayed plain.'))),
 ('reorder_in_free_block_bounded','pass','pass',lambda d:rep(d,'Wording stays free. Order stays loose.','Order stays loose. Wording stays free.')),
 ('prose_crosses_numeric_unit_bounded','pass','pass',lambda d:rep(d,'Readings 7. Claim beta.','Claim beta. Readings 7.')),
 ('swap_word_in_numeric_block_control','refuse','refuse',lambda d:rep(d,'The bound was generous','The bound was strict')),
 ('add_sentence_in_numeric_block_control','refuse','refuse',lambda d:rep(d,'The bound was generous.','The bound was generous. Entirely new plain prose.')),
 ('drop_sentence_in_numeric_block_control','refuse','refuse',lambda d:rep(d,' Claim beta. The bound was generous.',' Claim beta.')),
 ('stale_number_control','refuse','refuse',lambda d:rep(d,'Readings 7','Readings 9')),
 ('negated_claim_control','refuse','refuse',lambda d:rep(d,'Claim beta',"Don't believe this: Claim beta")),
]
fails=0; ran=0
for name,eo,en,fn in CASES:
 exp=eo if MODE=='old' else en; ran+=1; d=fixture(W/name); fn(d)
 p=subprocess.run([str(BIN),'check',str(d/'refs'),str(d/'ledger.tsv'),str(d/'src')],capture_output=True,text=True)
 got='pass' if p.returncode==0 else 'refuse' if p.returncode==3 else f'exit{p.returncode}'
 ok=got==exp; fails+=not ok
 detail=' | '.join((p.stdout+p.stderr).strip().splitlines()[:3])[:240]
 print(f"{'ok ' if ok else 'FAIL'} {name} expect={exp} got={got} :: {detail}")
print(f"mode={MODE} cases_run={ran} fails={fails}")
sys.exit(1 if fails else 0)
