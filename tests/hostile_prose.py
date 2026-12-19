import subprocess,pathlib,shutil,sys
# usage: hostile_prose.py <binary> <mode: old|new> <workdir>
# Planted 2026-12-17 BEFORE the fix: mode=old shows the misses firsthand.
# Named limit under test: non-numeric prose swap. The old validator pins
# numeric tokens, numeric contexts, claims, names, order, and headings,
# but a non-numeric sentence standing in the same blank-line block as a
# measured (numeric) unit could be swapped, added, or dropped freely.
# Bounded rule under test (mode=new): every non-numeric unit (line or
# sentence, normalized, at least one letter) that shares a blank-line
# block with at least one numeric unit is pinned as a PROSE row keyed
# "<sorted distinct numeric tokens of its block> :: <exact unit>", with
# multiplicity, per file. Prose in blocks with no numeric unit stays
# free. Nothing else changes; no new vocabulary.
BIN=pathlib.Path(sys.argv[1]).resolve(); MODE=sys.argv[2]; W=pathlib.Path(sys.argv[3])
REFS={'census':'refs/census-cost-follows-entries.md','readings':'refs/five-readings-that-lie.md','homelab':'refs/homelab-2026-12-12/homelab-readings-reference.md'}
def fixture(d):
 if d.exists(): shutil.rmtree(d)
 (d/'refs/homelab-2026-12-12').mkdir(parents=True); (d/'src').mkdir()
 (d/REFS['census']).write_text("## Verified\nMeasured 1 2 3 35.674 and ext4. Claim alpha 35.674 seconds. Spare 262 entries here.\n## Caveats\nLicence: MIT. Agent Embassy.\n")
 (d/REFS['readings']).write_text("# Readings\n\nReadings 7. Claim beta. The bound was generous.\n\nPlain notes here. Wording stays free.\n")
 (d/REFS['homelab']).write_text("# Homelab\n\nHomelab 8. Claim gamma. The operator's note stands.\n")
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
 ('swap_word_in_numeric_block','pass','refuse',lambda d:rep(d,'The bound was generous','The bound was strict')),
 ('swap_sentence_in_numeric_block','pass','refuse',lambda d:rep(d,'The bound was generous','A wholly different qualifier stands')),
 ('add_sentence_in_numeric_block','pass','refuse',lambda d:rep(d,'The bound was generous.','The bound was generous. Entirely new plain prose.')),
 ('drop_sentence_in_numeric_block','pass','refuse',lambda d:rep(d,' Claim beta. The bound was generous.',' Claim beta.')),
 ('swap_in_free_block_bounded','pass','pass',lambda d:rep(d,'Wording stays free','Wording stays loose')),
 ('add_in_free_block_bounded','pass','pass',lambda d:rep(d,'Wording stays free.','Wording stays free. Extra free words follow.')),
 ('move_sentence_to_free_block','pass','refuse',lambda d:(rep(d,' Claim beta. The bound was generous.',' Claim beta.'),rep(d,'Wording stays free.','Wording stays free. The bound was generous.'))),
 ('reorder_sentences_in_block_limit','pass','pass',lambda d:rep(d,'Claim beta. The bound was generous.','The bound was generous. Claim beta.')),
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
