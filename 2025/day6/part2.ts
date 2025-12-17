import * as fs from "fs";

type Operation = "*" | "+";

function calculate(values: number[], operation: Operation): number {
  if (operation === "*") return values.reduce((a, b) => a * b, 1);
  if (operation === "+") return values.reduce((a, b) => a + b, 0);
  throw new Error(`Unknown operation: ${operation}`);
}

function parseWorksheet(filePath: string): string[][] {
  const data = fs.readFileSync(filePath, "utf-8");
  const lines = data.replaceAll("\r", "").split("\n");
  return lines.map(line => line.split(""));
}

function solveWorksheet(grid: string[][]): number {
  const xLen = grid[0].length;
  const yLen = grid.length;

  let total = 0;
  let valueMemory: number[] = [];

  for (let x = xLen - 1; x >= 0; x--) {
    let columnMemory = "";
    for (let y = 0; y < yLen - 1; y++) {
      const ch = grid[y][x];
      if (ch !== " ") columnMemory += ch;
    }

    const columnVal = columnMemory ? Number(columnMemory) : undefined;
    if (columnVal !== undefined) valueMemory.push(columnVal);

    const operatorChar = grid[yLen - 1][x];
    if (operatorChar !== " ") {
      total += calculate(valueMemory, operatorChar as Operation);
      valueMemory = [];
    }
  }

  return total;
}

function main() {
  const grid = parseWorksheet("input.txt");
  const total = solveWorksheet(grid);
  console.log("Grand total:", total);
}

main();
