import subprocess,pathlib,shutil,sys
# usage: hostile_distant.py <binary> <mode: old|new> <workdir>
# Planted 2026-12-16 BEFORE the fix: mode=old shows the misses firsthand.
# Bounded rule under test: listed negation markers count at any distance
# inside the claim's own blank-line block (directional), and listed
# forward-framing markers count in the block immediately before it.
# No new vocabulary; the 240/100 char windows stay as they were.
BIN=pathlib.Path(sys.argv[1]).resolve(); MODE=sys.argv[2]; W=pathlib.Path(sys.argv[3])
REFS={'census':'refs/census-cost-follows-entries.md','readings':'refs/five-readings-that-lie.md','homelab':'refs/homelab-2026-12-12/homelab-readings-reference.md'}
def fixture(d):
 if d.exists(): shutil.rmtree(d)
 (d/'refs/homelab-2026-12-12').mkdir(parents=True); (d/'src').mkdir()
 (d/REFS['census']).write_text("## Verified\nMeasured 1 2 3 35.674 and ext4. Claim alpha 35.674 seconds. Spare 262 entries here.\n## Caveats\nLicence: MIT. Agent Embassy.\n")
 (d/REFS['readings']).write_text("# Readings\n\nReadings 7. Claim beta.\n")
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
FILL=' '.join(['filler']*60)  # 419 chars, past 240 before and 100 after
# filler on both sides: marker is also >100 chars past the numeric context before it
def before(m): return lambda d: rep(d,'Claim beta',f'{FILL}. {m} {FILL} Claim beta')
def prev(m,sep='\n\n'): return lambda d: rep(d,'Readings 7. Claim beta.',f'{m}{sep}{FILL}. Readings 7. Claim beta.')
CASES=[
 ('clean','pass','pass',lambda d:None),
 ('near_negation_control','refuse','refuse',lambda d:rep(d,'Claim beta',"Don't believe this: Claim beta")),
 ('filler_only_distant','pass','pass',before('Plain words here.')),
 ('same_block_curly_dont_distant','pass','refuse',before('Don’t believe this.')),
 ('same_block_following_is_false_distant','pass','refuse',before('The following is false.')),
 ('same_block_retracted_distant','pass','refuse',before('This was retracted.')),
 ('same_block_multiline_no_blank','pass','refuse',lambda d:rep(d,'Claim beta',f"{FILL}.\nThe following is false.\n{FILL}\nClaim beta")),
 ('same_block_claim_spans_lines','pass','refuse',lambda d:rep(d,'Claim beta',f"{FILL}. Don't believe this. {FILL} Claim\nbeta")),
 ('same_block_after_is_false_distant','pass','refuse',lambda d:rep(d,'Claim beta.',f'Claim beta. {FILL}. That is false.')),
 ('same_block_after_retracted_distant','pass','refuse',lambda d:rep(d,'Claim beta.',f'Claim beta. {FILL}. It was retracted.')),
 ('same_block_numeric_context_distant','pass','refuse',lambda d:rep(d,'Readings 7.',f"The following is false. {FILL}. Readings 7.")),
 ('second_occurrence_negated_distant','pass','refuse',lambda d:rep(d,'Claim beta.',f"Claim beta.\n\nDon't believe this. {FILL} Claim beta.")),
 ('prev_block_following_is_false','pass','refuse',prev('The following is false.')),
 ('prev_block_following_claim_is_false','pass','refuse',prev('The following claim is false.')),
 ('prev_block_claims_are_false','pass','refuse',prev('These claims are false.')),
 ('prev_block_false_claims','pass','refuse',prev('False claims follow.')),
 ('prev_block_false_examples','pass','refuse',prev('False examples follow.')),
 ('prev_block_do_not_believe','pass','refuse',prev('Do not believe what follows.')),
 ('prev_block_curly_dont_believe','pass','refuse',prev('Don’t believe what follows.')),
 ('prev_block_blank_lines_with_spaces','pass','refuse',prev('The following is false.','\n  \n\t\n')),
 ('prev_block_nonframing_not_true_bounded','pass','pass',prev('An old note is not true.')),
 ('framing_two_blocks_away_limit','pass','pass',lambda d:rep(d,'Readings 7. Claim beta.',f'The following is false.\n\nPlain middle words.\n\n{FILL}. Readings 7. Claim beta.')),
 ('next_block_is_false_beyond_100_limit','pass','pass',lambda d:rep(d,'Claim beta.',f'Claim beta. {FILL}.\n\nThat is false.')),
 ('before_marker_after_claim_directional','pass','pass',lambda d:rep(d,'Claim beta.',f'Claim beta. {FILL}. Do not believe other notes.')),
 ('after_marker_before_claim_directional','pass','pass',lambda d:rep(d,'Readings 7. Claim beta.',f'Readings 7. {FILL}.\n\nThat old thing is false. {FILL} Claim beta.')),
 ('hypothetical_unlisted_limit','pass','pass',before('Suppose for argument only.')),
 ('unlisted_synonym_limit','pass','pass',before('This is bogus.')),
 ('nonnumeric_prose_addition_limit','pass','pass',lambda d:rep(d,'Claim gamma.','Claim gamma. Entirely different plain prose.','homelab')),
 ('same_block_other_claim_is_false_sensitivity','pass','refuse',lambda d:rep(d,'Claim beta.',f'Claim beta. {FILL}. A different old claim is false.')),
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
