import * as fs from "fs";

type Problem = {
  numbers: number[];
  operator: string;
};

const content = fs.readFileSync("input.txt", "utf-8");

function parseWorksheet(input: string): Problem[] {
  const lines = input.split("\n").map(l => l.replace(/\r$/, ""));
  const height = lines.length;
  const width = Math.max(...lines.map(l => l.length));

  const grid = lines.map(l => l.padEnd(width, " "));

  const columns: string[] = [];
  for (let c = 0; c < width; c++) {
    let colText = "";
    for (let r = 0; r < height; r++) {
      colText += grid[r][c];
    }
    columns.push(colText);
  }

  const problems: Problem[] = [];
  let currentCols: string[] = [];

  for (const col of columns) {
    if (col.trim() === "") {
      if (currentCols.length > 0) {
        problems.push(processColumns(currentCols));
        currentCols = [];
      }
    } else {
      currentCols.push(col);
    }
  }

  if (currentCols.length > 0) problems.push(processColumns(currentCols));

  return problems;
}

function processColumns(cols: string[]): Problem {
  const height = cols[0].length;

  const numbers: number[] = [];
  for (let row = 0; row < height - 1; row++) {
    let numStr = "";
    for (const col of cols) {
      const ch = col[row];
      if (/\d/.test(ch)) numStr += ch;
    }
    if (numStr) numbers.push(parseInt(numStr));
  }

  const lastRowIndex = height - 1;
  let operator = "";
  for (const col of cols) {
    const ch = col[lastRowIndex];
    if (ch.trim()) {
      operator = ch;
      break;
    }
  }

  return { numbers, operator };
}

function evaluate(problem: Problem): number {
  if (problem.operator === "+") return problem.numbers.reduce((a, b) => a + b, 0);
  if (problem.operator === "*") return problem.numbers.reduce((a, b) => a * b, 1);
  throw new Error(`Unknown operator: ${problem.operator}`);
}

const problems = parseWorksheet(content);

const grandTotal = problems.map(evaluate).reduce((a, b) => a + b, 0);
console.log("Grand total:", grandTotal);
