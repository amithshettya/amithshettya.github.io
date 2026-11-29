use serde::Deserialize;

#[derive(Clone, Debug, Deserialize)]
pub struct Post {
    pub title: String,
    pub date: String,
    pub category: String,
    pub slug: String,
    pub description: String,
    pub featured: bool,
    pub content: String,
}

pub const CATEGORIES: &[(&str, &str)] = &[
    ("distributed-systems", "Distributed Systems"),
    ("databases", "Databases"),
    ("networking", "Networking"),
    ("operating-systems", "Operating Systems"),
    ("computer-architecture", "Computer Architecture"),
    ("economics", "Economics"),
    ("physics", "Physics"),
    ("math", "Math"),
];

pub const NAV_LINKS: &[(&str, &str, &str)] = &[
    ("/", "Home", "home"),
    ("/about", "About", "about"),
    ("/blog", "Blog", "blog"),
];

static POSTS: std::sync::OnceLock<Vec<Post>> = std::sync::OnceLock::new();

pub fn posts() -> &'static Vec<Post> {
    POSTS.get_or_init(|| {
        serde_json::from_str(include_str!("data/posts.json")).expect("valid posts.json")
    })
}

pub fn category_name(slug: &str) -> String {
    CATEGORIES
        .iter()
        .find(|(s, _)| *s == slug)
        .map(|(_, name)| (*name).to_string())
        .unwrap_or_else(|| slug.to_string())
}

pub fn category_count(slug: &str) -> usize {
    posts().iter().filter(|p| p.category == slug).count()
}

pub fn post(category: &str, slug: &str) -> Option<&'static Post> {
    posts()
        .iter()
        .find(|p| p.category == category && p.slug == slug)
}

pub fn post_index(category: &str, slug: &str) -> Option<usize> {
    posts()
        .iter()
        .position(|p| p.category == category && p.slug == slug)
}

/// Mirrors the React helper: strip tags, count whitespace-separated words,
/// then ceil(words / 200) with a one-minute floor.
pub fn reading_time(html: &str) -> String {
    let mut text = String::with_capacity(html.len());
    let mut in_tag = false;
    for ch in html.chars() {
        match ch {
            '<' => in_tag = true,
            '>' => in_tag = false,
            _ if !in_tag => text.push(ch),
            _ => {}
        }
    }
    let words = text.split_whitespace().count();
    let minutes = std::cmp::max(1, words.div_ceil(200));
    format!("{minutes} min read")
}
