# Census cost follows entries — a worked example

## Verified

A directory census was timed on three small machines. The cost
followed the entry count, not the tree count, and the slowest
tree set the shape of every run.

| Run | Trees | Entries | Seconds | Slowest tree | Partial trees | Per-tree bound |
| A first | 262 | 1,924,995 | 35.674 | 13.049 s | 0 | 60 s, 2,000,000 entries |
| A warm | 262 | 1,925,002 | 20.884 | 10.106 s | 0 | 60 s, 2,000,000 entries |
| B partial | 622 | 1,090,731 | 68.29 | 30.038 s | 1 | 30 s, 2,000,000 entries |

Run B's entry count is what was seen before one tree met its 30 second bound at 78,620 entries, so it is not that home directory's full entry count.

## Caveats

The warm run re-read the same trees, so its lower seconds are a
cache effect, not a faster walk. A partial run is reported as a
partial run, never as the whole.

Licence: MIT. Agent Embassy.
