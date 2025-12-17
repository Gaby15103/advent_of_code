from itertools import combinations

junctions = []
with open("input.txt") as f:
    for line in f:
        x, y, z = map(int, line.strip().split(","))
        junctions.append((x, y, z))

n = len(junctions)

edges = []
for i, j in combinations(range(n), 2):
    x1, y1, z1 = junctions[i]
    x2, y2, z2 = junctions[j]
    dist2 = (x1 - x2)**2 + (y1 - y2)**2 + (z1 - z2)**2
    edges.append((dist2, i, j))

edges.sort()

class UnionFind:
    def __init__(self, n):
        self.parent = list(range(n))
        self.count = n

    def find(self, x):
        if self.parent[x] != x:
            self.parent[x] = self.find(self.parent[x])
        return self.parent[x]

    def union(self, a, b):
        ra, rb = self.find(a), self.find(b)
        if ra == rb:
            return False
        self.parent[rb] = ra
        self.count -= 1
        return True

uf = UnionFind(n)

for _, i, j in edges:
    if uf.union(i, j):
        if uf.count == 1:
            x1 = junctions[i][0]
            x2 = junctions[j][0]
            print("Result:", x1 * x2)
            break
