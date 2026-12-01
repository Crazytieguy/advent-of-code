import collections
import math
from pathlib import Path


def part_a(input: str):
    counts = collections.Counter(int(line) for line in input.splitlines())
    return math.prod(k for k, _ in counts.most_common(3))


def part_b(input: str):
    counts = collections.Counter(int(line) for line in input.splitlines())
    return math.prod(k for k, _ in counts.most_common()[-3:])


SAMPLE_INPUT = """57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76
"""
SAMPLE_INPUT_B = SAMPLE_INPUT
INPUT = (Path(__file__).parent / "data.txt").read_text()


def test_part_a(capsys):
    assert part_a(SAMPLE_INPUT) == 186276
    with capsys.disabled():
        print(f"\nPart A: {part_a(INPUT)}", end=" ")


def test_part_b(capsys):
    assert part_b(SAMPLE_INPUT_B) == 193050
    with capsys.disabled():
        print(f"\nPart B: {part_b(INPUT)}", end=" ")
