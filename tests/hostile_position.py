import subprocess,pathlib,shutil,sys
# usage: hostile_position.py <binary> <mode: old|new> <workdir>
# Planted 2026-12-19 BEFORE the fix: mode=old shows the miss firsthand.
# Named limit under test: prose POSITION relative to numeric units.
# The current copy (the 2026-12-17 prose-order closure) pins pinned
# prose as a multiset (PROSE) and pins prose-to-prose order whole
# (PROSEORDER), but a pinned sentence that crosses a numeric unit
# inside its measured block while keeping its order among the prose
# units passes unseen: neither the multiset nor the prose sequence
# records where the sentence stood among the block's numbers.
# Bounded rule under test (mode=new): a PROSEPOS row per pinned-prose
# occurrence, "<prose index>:<numeric units before it in its block>:
# <sig> :: <exact unit>", count=1, compared index by index -- the
# same indexed-sequence shape as ORDER and PROSEORDER. PROSE and
# PROSEORDER rows stay as they are. Nothing else changes; no new
# vocabulary; prose in number-free blocks stays free, and crossing a
# letter-free, number-free unit stays free by design.
BIN=pathlib.Path(sys.argv[1]).resolve(); MODE=sys.argv[2]; W=pathlib.Path(sys.argv[3])
REFS={'census':'refs/census-cost-follows-entries.md','readings':'refs/five-readings-that-lie.md','homelab':'refs/homelab-2026-12-12/homelab-readings-reference.md'}
def fixture(d):
 if d.exists(): shutil.rmtree(d)
 (d/'refs/homelab-2026-12-12').mkdir(parents=True); (d/'src').mkdir()
 (d/REFS['census']).write_text("## Verified\nMeasured 1 2 3 35.674 and ext4. Claim alpha 35.674 seconds. Spare 262 entries here.\n## Caveats\nLicence: MIT. Agent Embassy.\n")
 (d/REFS['readings']).write_text("# Readings\n\nReadings 7. Claim beta. Counted 12 units twice. The bound was generous. The operator agreed. The note stayed plain.\n***\nA closing plain line.\n\nPlain notes here. Wording stays free. Order stays loose.\n")
 (d/REFS['homelab']).write_text("# Homelab\n\nHomelab 8. Claim gamma.\nThe operator's note stands.\nA second plain line follows.\n")
 (d/'src/source.md').write_text("needle-one\n")
 toks=[('census','1',1),('census','2',1),('census','3',1),('census','35.674',2),('census','262',1),('readings','7',1),('readings','12',1),('homelab','8',1)]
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
 ('prose_crosses_one_numeric_unit','pass','refuse',lambda d:rep(d,'Readings 7. Claim beta.','Claim beta. Readings 7.')),
 ('prose_crosses_two_numeric_units','pass','refuse',lambda d:rep(d,'Readings 7. Claim beta. Counted 12 units twice.','Readings 7. Counted 12 units twice. Claim beta.')),
 ('prose_crosses_numeric_in_homelab','pass','refuse',lambda d:rep(d,'Homelab 8. Claim gamma.','Claim gamma. Homelab 8.','homelab')),
 ('prose_crosses_numeric_backward','pass','refuse',lambda d:rep(d,'Counted 12 units twice. The bound was generous.','The bound was generous. Counted 12 units twice.')),
 ('prose_crosses_letterfree_unit_bounded','pass','pass',lambda d:rep(d,'***\nA closing plain line.','A closing plain line.\n***')),
 ('reorder_in_free_block_bounded','pass','pass',lambda d:rep(d,'Wording stays free. Order stays loose.','Order stays loose. Wording stays free.')),
 ('reorder_two_sentences_in_block_control','refuse','refuse',lambda d:rep(d,'The bound was generous. The operator agreed.','The operator agreed. The bound was generous.')),
 ('swap_word_in_numeric_block_control','refuse','refuse',lambda d:rep(d,'The bound was generous','The bound was strict')),
 ('add_sentence_in_numeric_block_control','refuse','refuse',lambda d:rep(d,'The bound was generous.','The bound was generous. Entirely new plain prose.')),
 ('drop_sentence_in_numeric_block_control','refuse','refuse',lambda d:rep(d,' Claim beta. Counted 12 units twice.',' Counted 12 units twice.')),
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
