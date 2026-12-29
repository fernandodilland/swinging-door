"""An independent version, with exact fractions, of what the crate does. Run with:

    python kept.py > kept.txt     # series, and which points have to be kept
    python kept.py table          # a comparison with the classic algorithm

`kept` keeps the last point whose line leaves all the previous ones within the tolerance,
and gives up when no later point can, or 16 points after it.
"""
import math
import random
import sys
from fractions import Fraction


def kept(points, tolerance, recent=16):
    result, start, i = [0], 0, 1
    while i < len(points):
        low, high, best, j = -math.inf, math.inf, i, i
        while j < len(points):
            time = points[j][0] - points[start][0]
            change = points[j][1] - points[start][1]
            if low <= change / time <= high:
                best = j
            low = max(low, (change - tolerance) / time)
            high = min(high, (change + tolerance) / time)
            if low > high or j - best == recent:
                break
            j += 1
        result.append(best)
        start, i = best, best + 1
    return result


def classic(points, tolerance):
    result, start, low, high = [0], 0, -math.inf, math.inf
    for i in range(1, len(points)):
        def door(j, low, high):
            time = points[j][0] - points[start][0]
            change = points[j][1] - points[start][1]
            return max(low, (change - tolerance) / time), min(high, (change + tolerance) / time)
        low, high = door(i, low, high)
        if low > high:
            start = i - 1
            result.append(start)
            low, high = door(i, -math.inf, math.inf)
    return result + [len(points) - 1]


def fewest(points, tolerance):
    """The lowest number of real points that keep all of them within the tolerance."""
    count = [math.inf] * len(points)
    count[0] = 1
    for start in range(len(points)):
        low, high = -math.inf, math.inf
        for j in range(start + 1, len(points)):
            time = points[j][0] - points[start][0]
            change = points[j][1] - points[start][1]
            if low <= change / time <= high:
                count[j] = min(count[j], count[start] + 1)
            low = max(low, (change - tolerance) / time)
            high = min(high, (change + tolerance) / time)
            if low > high:
                break
    return count[-1]


def farthest(points, places):
    worst = 0
    for a, b in zip(places, places[1:]):
        slope = (points[b][1] - points[a][1]) / (points[b][0] - points[a][0])
        for time, value in points[a:b]:
            worst = max(worst, abs(points[a][1] + slope * (time - points[a][0]) - value))
    return worst


def series(count, number):
    random.seed(7)
    walk, value, times = [], 0, 0
    for _ in range(count):
        value += random.gauss(0, 0.3)
        times += random.randint(1, 5)
        walk.append((times, value))
    noise = lambda size: random.gauss(0, size)
    result = {
        "a random walk": walk,
        "a wave with noise": [(t, 10 * math.sin(t / 200) + noise(0.3)) for t in range(count)],
        "steps with noise": [(t, t // 300 * 7 % 5 + noise(0.1)) for t in range(count)],
        "a smooth wave": [(t, 10 * math.sin(t / 200)) for t in range(count)],
        "only noise": [(t, noise(1)) for t in range(count)],
    }
    return {k: [(number(t), number(f"{v:.3f}")) for t, v in s] for k, s in result.items()}


if sys.argv[1:] == ["table"]:
    for name, points in series(20_000, float).items():
        old, new = classic(points, 1.0), kept(points, 1.0)
        print(f"{name}: classic {len(old)}, {farthest(points, old):.2f}; new {len(new)}, "
              f"{farthest(points, new):.4f}; fewest {fewest(points, 1.0)}")
else:
    for points in series(1000, Fraction).values():
        print(" ".join(f"{t}:{float(v)}" for t, v in points))
        for tolerance in ["0.10005", "0.5005", "1.0005"]:
            print(tolerance, *kept(points, Fraction(tolerance)))
