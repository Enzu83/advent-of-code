import sys

import matplotlib.pyplot as plt

with open(sys.argv[1], "r") as file:
    points = [
            tuple(map(int, line.strip().split(",")))
            for line in file
            if line.strip()
        ]
    
x, y = zip(*points)
plt.scatter(x, y)
plt.show()
