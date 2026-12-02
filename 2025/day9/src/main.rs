use std::cmp::{max, min};

fn main() {
    let input = std::fs::read_to_string("input.txt")
        .expect("failed to read input.txt");

    let points = make_array_point(&input);
    let biggest: ((i64, i64), (i64, i64)) = find_biggest_rectangle(points.clone());

    println!(
        "the biggest rectangle possible for part 1 is : \n\
        p1:{},{} p2:{},{}\n\
        with a value of {}\n\n",
        biggest.0.0, biggest.0.1, biggest.1.0, biggest.1.1,
        calc_rectangle(biggest.0, biggest.1)
    );

    let biggest = find_biggest_rectangle_part2(&points);

    println!(
        "the biggest valid rectangle possible for part 2 is : \n\
        p1:{},{} p2:{},{}\n\
        with a value of {}",
        biggest.0.0, biggest.0.1, biggest.1.0, biggest.1.1,
        calc_rectangle(biggest.0, biggest.1)
    );
}

fn make_array_point(input: &str) -> Vec<(i64, i64)> {
    input.lines()
        .filter(|line| !line.trim().is_empty())
        .filter_map(|line| {
            let (x_str, y_str) = line.split_once(',')?;
            let x = x_str.trim().parse::<i64>().ok()?;
            let y = y_str.trim().parse::<i64>().ok()?;
            Some((x, y))
        })
        .collect()
}

fn find_biggest_rectangle(points: Vec<(i64, i64)>) -> ((i64, i64), (i64, i64)) {
    let mut biggest_area = 0;
    let mut best_pair = ((0, 0), (0, 0));
    let n = points.len();

    for i in 0..n {
        let p1 = points[i];
        for j in (i + 1)..n {
            let p2 = points[j];

            let current_area = calc_rectangle(p1, p2);

            if current_area > biggest_area {
                biggest_area = current_area;
                best_pair = (p1, p2);
            }
        }
    }
    best_pair
}

fn calc_rectangle(point_1: (i64, i64), point_2: (i64, i64)) -> i64 {
    let length = (point_1.0 - point_2.0).abs() + 1;
    let height = (point_1.1 - point_2.1).abs() + 1;
    length * height
}

fn find_biggest_rectangle_part2(points: &[(i64, i64)]) -> ((i64, i64), (i64, i64)) {
    let n = points.len();

    let mut edges = Vec::with_capacity(n);
    for i in 0..n {
        let p1 = points[i];
        let p2 = points[(i + 1) % n];
        edges.push((p1, p2));
    }

    let mut pairs = Vec::new();
    for i in 0..n {
        for j in (i + 1)..n {
            let p1 = points[i];
            let p2 = points[j];
            let area = calc_rectangle(p1, p2);
            pairs.push((area, p1, p2));
        }
    }
    pairs.sort_by(|a, b| b.0.cmp(&a.0));

    for (_, p1, p2) in pairs {
        if is_rectangle_valid(p1, p2, &edges) {
            return (p1, p2);
        }
    }

    ((0, 0), (0, 0))
}

fn is_rectangle_valid(p1: (i64, i64), p2: (i64, i64), edges: &[((i64, i64), (i64, i64))]) -> bool {
    let min_x = min(p1.0, p2.0);
    let max_x = max(p1.0, p2.0);
    let min_y = min(p1.1, p2.1);
    let max_y = max(p1.1, p2.1);

    let inner_min_x = min_x + 1;
    let inner_max_x = max_x - 1;
    let inner_min_y = min_y + 1;
    let inner_max_y = max_y - 1;

    for &(e1, e2) in edges {
        let e_min_x = min(e1.0, e2.0);
        let e_max_x = max(e1.0, e2.0);
        let e_min_y = min(e1.1, e2.1);
        let e_max_y = max(e1.1, e2.1);

        let overlap_x = max(e_min_x, inner_min_x) <= min(e_max_x, inner_max_x);
        let overlap_y = max(e_min_y, inner_min_y) <= min(e_max_y, inner_max_y);

        if overlap_x && overlap_y {
            return false;
        }
    }

    true
}