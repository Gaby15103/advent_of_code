from itertools import combinations
from functools import reduce
import operator

junctions = []
with open("input.txt") as f:
    for line in f:
        x, y, z = map(int, line.strip().split(","))
        junctions.append((x, y, z))

edges = []
for i, j in combinations(range(len(junctions)), 2):
    x1, y1, z1 = junctions[i]
    x2, y2, z2 = junctions[j]
    dist2 = (x1 - x2)**2 + (y1 - y2)**2 + (z1 - z2)**2
    edges.append((dist2, i, j))

edges.sort()

class UnionFind:
    def __init__(self, n):
        self.parent = list(range(n))
        self.size = [1]*n

    def find(self, x):
        if self.parent[x] != x:
            self.parent[x] = self.find(self.parent[x])
        return self.parent[x]

    def union(self, x, y):
        px, py = self.find(x), self.find(y)
        if px == py:
            return False
        if self.size[px] < self.size[py]:
            px, py = py, px
        self.parent[py] = px
        self.size[px] += self.size[py]
        return True

    def component_sizes(self):
        roots = {}
        for i in range(len(self.parent)):
            r = self.find(i)
            roots[r] = self.size[r]
        return sorted(roots.values(), reverse=True)

uf = UnionFind(len(junctions))
for dist2, i, j in edges[:1000]:
    uf.union(i, j)


sizes = uf.component_sizes()
result = reduce(operator.mul, sizes[:3])
print("Result:", result)
