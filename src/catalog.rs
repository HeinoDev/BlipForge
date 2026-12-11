pub struct SpriteEntry {
    pub id: u16,
    pub name: &'static str,
    pub image_url: &'static str,
}

pub fn sprites() -> impl Iterator<Item = SpriteEntry> {
    include_str!("sprites.tsv").lines().map(|line| {
        let (id, sprite) = line.split_once('\t').expect("sprite catalog row");
        let (name, image_url) = sprite.split_once('\t').expect("sprite catalog image");
        SpriteEntry {
            id: id.parse().expect("sprite catalog ID"),
            name,
            image_url,
        }
    })
}

pub fn search(query: &str) -> impl Iterator<Item = SpriteEntry> {
    let query = normalize(query);
    let id = query.parse::<u16>().ok();
    sprites().filter(move |sprite| {
        id == Some(sprite.id) || (id.is_none() && sprite.name.contains(&query))
    })
}

pub fn normalize(name: &str) -> String {
    name.trim().to_ascii_lowercase().replace([' ', '-'], "_")
}
