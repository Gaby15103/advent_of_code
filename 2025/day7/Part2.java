import java.io.IOException;
import java.nio.file.Files;
import java.nio.file.Paths;

public class Part2 {
    public static void main(String[] args) throws IOException {
        String content = Files.readString(Paths.get("input.txt")).replace("\r", "");
        char[][] grid = content.lines().map(String::toCharArray).toArray(char[][]::new);
        int rows = grid.length;
        int cols = grid[0].length;

        long[] current = new long[cols];
        for (int c = 0; c < cols; c++) {
            if (grid[0][c] == 'S') {
                current[c] = 1;
                break;
            }
        }

        for (int r = 1; r < rows; r++) {
            long[] next = new long[cols];
            for (int c = 0; c < cols; c++) {
                if (current[c] == 0) continue;
                char cell = grid[r][c];
                if (cell == '.') {
                    next[c] += current[c];
                } else if (cell == '^') {
                    if (c - 1 >= 0) next[c - 1] += current[c];
                    if (c + 1 < cols) next[c + 1] += current[c];
                }
            }
            current = next;
        }

        long totalTimelines = 0;
        for (long t : current) totalTimelines += t;
        System.out.println("Total timelines: " + totalTimelines);
    }
}
