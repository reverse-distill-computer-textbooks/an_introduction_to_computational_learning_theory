"""Learn monotone Boolean conjunctions from labeled binary feature masks."""
import sys
from itertools import product


def fit(rows, width):
    """Return a required-bit mask, or None for the always-false rule."""
    required = None
    for x, positive in rows:
        if not 0 <= x < 1 << width:
            raise ValueError("feature mask outside domain")
        if positive:
            required = x if required is None else required & x
    if any(predict(required, x) != y for x, y in rows):
        raise ValueError("no consistent hypothesis")
    return required


def predict(required, x):
    return required is not None and x & required == required


def self_test():
    width = 3
    domain = range(1 << width)
    # Build oracle truth tables by intersecting individual columns.
    full = set(domain)
    columns = [{x for x in full if (x >> b) % 2} for b in range(width)]
    truth = [set()] + [full.intersection(*(columns[b] for b in range(width)
                 if choice[b])) for choice in product((False, True), repeat=width)]
    checked = 0
    for assignment in product((-1, 0, 1), repeat=len(domain)):
        yes = {x for x in domain if assignment[x] == 1}
        no = {x for x in domain if assignment[x] == 0}
        rows = [(x, assignment[x] == 1) for x in domain if assignment[x] >= 0]
        candidates = [t for t in truth if yes <= t and not no & t]
        try:
            model = fit(rows, width)
        except ValueError:
            assert not candidates
        else:
            assert candidates
            assert {x for x in domain if predict(model, x)} == set.intersection(*candidates)
        checked += 1
    print(f"passed {checked} partial labelings")


if __name__ == "__main__":
    if "--test" in sys.argv:
        self_test()
    else:
        model = fit([(0b111, True), (0b101, True), (0b011, False)], 3)
        print(f"required={model:03b}; prediction for 001={int(predict(model, 1))}")
