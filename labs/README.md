# Boolean conjunction lab

A test fixture has three binary indicators. Our target rule accepts when a fixed set of indicators are all on; other indicators are irrelevant. Begin with the strongest rule and retain only bits shared by every positive observation. No positives leave the always-false rule, explicitly included in this hypothesis class. This differs from the empty conjunction, which accepts everything.

The shared-bit rule is the strongest conjunction compatible with the positives. If it accepts a negative row, every weaker conjunction compatible with the positives would also accept that row. Reject the training set rather than quietly claiming consistency. The code assumes noise-free labels and does not claim a generalization bound from consistency alone.

From the repo root:

```sh
python3 labs/conjunction.py --test
rustc --edition=2021 -D warnings labs/conjunction.rs -o /tmp/conjunction
/tmp/conjunction --test
```

The oracle builds truth tables by intersecting feature columns and tries every monotone conjunction and the always-false rule. Tests compare whether a rule exists and the complete truth table of the strongest one across all 3⁸ = 6,561 partial labelings, including inconsistent ones. Without `--test`, the demo learns required mask `101` and rejects feature mask `001`.

Try withholding the positive row with feature mask `101`. The learned rule requires `111` and rejects the unseen positive. This is a concrete reason sample coverage matters.
