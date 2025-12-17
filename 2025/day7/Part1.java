import java.io.IOException;
import java.nio.file.Files;
import java.nio.file.Paths;

public class Part1 {
    public static void main(String[] args) {
        String content = Files.readString(Paths.get("input.txt")).replace("\r", "");
        char[][] grid = content.lines().map(String::toCharArray).toArray(char[][]::new);
        int rows = grid.length;
        int cols = grid[0].length;
        int splits = 0;
        int rows = grid.length;
        int cols = grid[0].length;
        
        for (int i = 0; i < rows - 1; i++) {
            for (int j = 0; j < cols; j++) {
                if (grid[i][j] == 'S' || grid[i][j] == '|') {
                    char below = grid[i + 1][j];

                    if (below == '.') {
                        grid[i + 1][j] = '|';
                    } else if (below == '^') {
                        if (j - 1 >= 0) grid[i + 1][j - 1] = '|';
                        if (j + 1 < cols) grid[i + 1][j + 1] = '|';
                        splits++;
                    }
                }
            }
        }   
        for(int i = 0; i < rows; i++) {
            for(int j = 0; j < cols; j++) {
               System.err.print(grid[i][j]);
            }
            System.err.println();
        }
        System.out.println("Number of split is : "+splits);
    }
}
