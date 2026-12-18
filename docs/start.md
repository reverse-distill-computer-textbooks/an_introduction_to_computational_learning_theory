# Start here

An independent companion to Michael J. Kearns and Umesh V. Vazirani’s *An Introduction to Computational Learning Theory* (MIT Press, 1994). The [printed contents](https://www.jeffreyheinz.net/classes/18S/materials/Kearns-Vairani-1994-Introduction-to-Computational-Learning-Thoery-Ch01.pdf) determine the order and section IDs.

## What counts as evidence of learning?

A **consistent classifier** fits the labeled sample but may still fail on unseen inputs. PAC analysis separates the chance of drawing an unhelpful sample from the probability that a fitted classifier makes an error on a fresh example. Other chapters vary the assumptions: add noise, allow queries, or limit what can be computed.

![Two probability levels: the drawn training set and errors on fresh examples](../assets/two-probabilities.svg)

## Conjunction lab

Learn a monotone conjunction of Boolean requirements on an original three-feature domain. Compare the fast learner with an independent truth-table oracle enumerating every consistent rule, including the always-false case. Exhaustive finite testing validates the implementation on this domain; it is not itself a distribution-independent sample bound.

- [Python implementation](../labs/conjunction.py)
- [Rust implementation](../labs/conjunction.rs)
- [Lab instructions](../labs/README.md)
