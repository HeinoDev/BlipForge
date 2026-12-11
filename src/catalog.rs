pub fn sprites() -> impl Iterator<Item = (u16, &'static str)> {
    include_str!("sprites.tsv").lines().map(|line| {
        let (id, name) = line.split_once('\t').expect("sprite catalog row");
        (id.parse().expect("sprite catalog ID"), name)
    })
}

pub fn normalize(name: &str) -> String {
    name.trim().to_ascii_lowercase().replace([' ', '-'], "_")
}
