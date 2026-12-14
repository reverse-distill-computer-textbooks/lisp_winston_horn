"""Two scans label rectangular Boolean images using four-neighbor adjacency."""
import sys
from collections import deque


def label(image):
    """Return a new image; zero is background, positive IDs use first-pixel order."""
    width = len(image[0]) if image else 0
    if any(len(row) != width for row in image):
        raise ValueError("image must be rectangular")
    provisional = [[0] * width for _ in image]
    parent = [0]

    def root(i):
        while i != parent[i]:
            parent[i] = parent[parent[i]]
            i = parent[i]
        return i

    for y, row in enumerate(image):
        for x, active in enumerate(row):
            if not active:
                continue
            north = provisional[y - 1][x] if y else 0
            west = provisional[y][x - 1] if x else 0
            if north and west:
                a, b = root(north), root(west)
                parent[max(a, b)] = min(a, b)
                provisional[y][x] = min(a, b)
            elif north or west:
                provisional[y][x] = north or west
            else:
                provisional[y][x] = len(parent)
                parent.append(len(parent))

    canonical = {}
    for row in provisional:
        for x, value in enumerate(row):
            if value:
                row[x] = canonical.setdefault(root(value), len(canonical) + 1)
    return provisional


def oracle(image):
    """Flood-fill from each first unvisited foreground pixel; no label equivalences."""
    height, width = len(image), len(image[0]) if image else 0
    out = [[0] * width for _ in image]
    group = 0
    for y in range(height):
        for x in range(width):
            if not image[y][x] or out[y][x]:
                continue
            group += 1
            out[y][x] = group
            queue = deque([(y, x)])
            while queue:
                r, c = queue.popleft()
                for nr, nc in [(r - 1, c), (r + 1, c), (r, c - 1), (r, c + 1)]:
                    if (0 <= nr < height and 0 <= nc < width
                            and image[nr][nc] and not out[nr][nc]):
                        out[nr][nc] = group
                        queue.append((nr, nc))
    return out


def test():
    for mask in range(1 << 16):
        image = [[bool(mask & (1 << (4*y + x))) for x in range(4)] for y in range(4)]
        assert label(image) == oracle(image), mask
    assert label([]) == []
    assert label([[], []]) == [[], []]
    try:
        label([[True], []])
    except ValueError:
        pass
    else:
        raise AssertionError("ragged image was accepted")
    print("65536 rectangular 4x4 masks matched the flood-fill oracle.")


if __name__ == "__main__":
    if sys.argv[1:] == ["--test"]:
        test()
    elif not sys.argv[1:]:
        for row in label([[True, False, True, False], [True, True, True, False],
                          [False, False, False, True]]):
            print(*row)
    else:
        raise SystemExit("usage: components.py [--test]")
