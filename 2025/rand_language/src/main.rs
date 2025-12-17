use rand::Rng;

fn main() {
    // List of some programming languages
    let languages = [
        "Rust", "Python", "Java", "C#", "C++",
        "Go", "JavaScript", "TypeScript", "Ruby", "Swift"
    ];

    let mut rng = rand::thread_rng();
    let choice = rng.gen_range(0..languages.len());

    println!("Randomly selected language: {}", languages[choice]);
}
