def count_accessible(input)
  grid = input.split("\n").map(&:chars)
  h = grid.length
  w = grid[0].length

  directions = [
    [-1, -1], [-1, 0], [-1, 1],
    [ 0, -1],          [ 0, 1],
    [ 1, -1], [ 1, 0], [ 1, 1]
  ]

  accessible = 0

  (0...h).each do |y|
    (0...w).each do |x|
      next unless grid[y][x] == '@'

      neighbors = 0

      directions.each do |dy, dx|
        ny = y + dy
        nx = x + dx

        next if ny < 0 || ny >= h || nx < 0 || nx >= w

        neighbors += 1 if grid[ny][nx] == '@'
      end

      accessible += 1 if neighbors < 4
    end
  end

  puts accessible
end

puts count_accessible(File.read("input.txt"))
