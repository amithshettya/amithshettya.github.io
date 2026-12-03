use leptos::prelude::*;
use leptos_router::components::A;
use leptos_router::hooks::use_location;

use crate::data;
use crate::tools::ToolsNav;

#[cfg(feature = "hydrate")]
pub fn init_theme() {
    if let Some(win) = web_sys::window() {
        if let Some(doc) = win.document() {
            if let Some(html) = doc.document_element() {
                let dark = win
                    .match_media("(prefers-color-scheme: dark)")
                    .ok()
                    .flatten()
                    .map(|m| m.matches())
                    .unwrap_or(false);
                let _ = html.class_list().toggle_with_force("dark", dark);
            }
        }
    }
}

#[component]
pub fn DarkModeToggle() -> impl IntoView {
    let toggle = move |_| {
        #[cfg(feature = "hydrate")]
        {
            if let Some(win) = web_sys::window() {
                if let Some(doc) = win.document() {
                    if let Some(html) = doc.document_element() {
                        if let Ok(dark) = html.class_list().toggle("dark") {
                            if let Ok(Some(storage)) = win.local_storage() {
                                let _ = storage
                                    .set_item("dark-mode", if dark { "true" } else { "false" });
                            }
                        }
                    }
                }
            }
        }
    };

    view! {
        <button
            class="dark-mode-toggle fixed top-4 right-4 z-50 p-2 rounded hover:bg-grid-line/50 dark:hover:bg-dark-grid-line/50 transition-colors text-ink-soft dark:text-dark-ink-soft"
            on:click=toggle
            aria-label="Toggle dark mode"
            aria-pressed="false"
        >
            <svg class="w-5 h-5 icon-moon" fill="none" stroke="currentColor" viewBox="0 0 24 24" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">
                <path d="M20.354 15.354A9 9 0 018.646 3.646 9.003 9.003 0 0012 21a9.003 9.003 0 008.354-5.646z"/>
            </svg>
            <svg class="w-5 h-5 icon-sun" fill="none" stroke="currentColor" viewBox="0 0 24 24" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">
                <circle cx="12" cy="12" r="5"/>
                <line x1="12" y1="1" x2="12" y2="3"/>
                <line x1="12" y1="21" x2="12" y2="23"/>
                <line x1="4.22" y1="4.22" x2="5.64" y2="5.64"/>
                <line x1="18.36" y1="18.36" x2="19.78" y2="19.78"/>
                <line x1="1" y1="12" x2="3" y2="12"/>
                <line x1="21" y1="12" x2="23" y2="12"/>
                <line x1="4.22" y1="19.78" x2="5.64" y2="18.36"/>
                <line x1="18.36" y1="5.64" x2="19.78" y2="4.22"/>
            </svg>
        </button>
    }
}

#[component]
pub fn MobileMenuButton() -> impl IntoView {
    let open = use_context::<RwSignal<bool>>().unwrap_or_else(|| RwSignal::new(false));

    view! {
        <button class="mobile-menu-btn" on:click=move |_| open.update(|o| *o = !*o) aria-label="Open menu">
            <svg class="w-5 h-5" fill="none" stroke="currentColor" viewBox="0 0 24 24" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">
                <line x1="3" y1="6" x2="21" y2="6"/>
                <line x1="3" y1="12" x2="21" y2="12"/>
                <line x1="3" y1="18" x2="21" y2="18"/>
            </svg>
        </button>
    }
}

#[component]
pub fn Sidebar() -> impl IntoView {
    let location = use_location();
    let open = use_context::<RwSignal<bool>>().unwrap_or_else(|| RwSignal::new(false));

    let path = Signal::derive(move || {
        location
            .pathname
            .get()
            .trim_end_matches('/')
            .to_string()
    });

    let search_category = Signal::derive(move || -> Option<String> {
        location
            .search
            .get()
            .trim_start_matches('?')
            .split('&')
            .find_map(|kv| {
                let (k, v) = kv.split_once('=')?;
                (k == "category").then(|| v.to_string())
            })
    });

    let active_pair = Signal::derive(move || -> (Option<String>, Option<String>) {
        let p = path.get();
        let rest = match p.strip_prefix("/blog/") {
            Some(r) => r,
            None => return (None, None),
        };
        let mut parts = rest.split('/');
        let category = parts.next().filter(|s| !s.is_empty()).map(str::to_string);
        let slug = parts.next().filter(|s| !s.is_empty()).map(str::to_string);
        if category.is_some() && slug.is_some() {
            (category, slug)
        } else {
            (None, None)
        }
    });

    let nav_items = data::NAV_LINKS
        .iter()
        .filter(|(_, _, page)| *page != "blog")
        .map(|(href, label, page)| {
            let href = (*href).to_string();
            let label = (*label).to_string();
            let page = (*page).to_string();
            let active = move || {
                if page == "home" {
                    path.get().is_empty()
                } else {
                    path.get() == format!("/{page}")
                }
            };
            view! {
                <A
                    href=href
                    attr:class=move || if active() { "sidebar-link sidebar-link-active" } else { "sidebar-link" }
                >
                    {label}
                </A>
            }
        })
        .collect_view();

    let categories = data::CATEGORIES
        .iter()
        .map(|(slug, name)| {
            let slug = (*slug).to_string();
            let name = (*name).to_string();

            let expanded = {
                let slug = slug.clone();
                Signal::derive(move || {
                    let (active_category, _) = active_pair.get();
                    search_category.get().as_deref() == Some(slug.as_str())
                        || active_category.as_deref() == Some(slug.as_str())
                })
            };

            let highlighted = {
                let slug = slug.clone();
                Signal::derive(move || {
                    let (_, active_slug) = active_pair.get();
                    search_category.get().as_deref() == Some(slug.as_str())
                        || (path.get().starts_with(&format!("/blog/{slug}")) && active_slug.is_none())
                })
            };

            let href = {
                let slug = slug.clone();
                move || {
                    if expanded.get() {
                        "/blog".to_string()
                    } else {
                        format!("/blog?category={slug}")
                    }
                }
            };

            let slug_for_posts = slug.clone();

            view! {
                <div
                    class=move || if expanded.get() { "sidebar-category expanded" } else { "sidebar-category" }
                    data-category-slug=slug.clone()
                >
                    <div class="category-header">
                        <A
                            href=href
                            attr:class=move || if highlighted.get() { "category-name category-active" } else { "category-name" }
                        >
                            {name}
                        </A>
                        <svg class="sidebar-chevron w-4 h-4" fill="none" stroke="currentColor" viewBox="0 0 24 24" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">
                            <polyline points="9 18 15 12 9 6"/>
                        </svg>
                    </div>
                    <Show when=move || expanded.get() fallback=|| ()>
                        <div class="sidebar-subposts">
                            {data::posts()
                                .iter()
                                .filter(|p| p.category == slug_for_posts)
                                .cloned()
                                .map(|post| {
                                    let href = format!("/blog/{}/{}", post.category, post.slug);
                                    let post_slug = post.slug.clone();
                                    let active = move || {
                                        let (_, active_slug) = active_pair.get();
                                        active_slug.as_deref() == Some(post_slug.as_str())
                                    };
                                    view! {
                                        <A
                                            href=href
                                            attr:class=move || if active() { "sidebar-subpost sidebar-subpost-active" } else { "sidebar-subpost" }
                                        >
                                            {post.title}
                                        </A>
                                    }
                                })
                                .collect_view()}
                        </div>
                    </Show>
                </div>
            }
        })
        .collect_view();

    view! {
        <div
            class=move || if open.get() { "sidebar-overlay open" } else { "sidebar-overlay" }
            on:click=move |_| open.set(false)
        ></div>
        <aside class=move || {
            let base = "sidebar-nav w-64 border-r border-grid-strong bg-ground/80 backdrop-blur-sm p-6 flex flex-col relative z-40 shrink-0 dark:bg-dark-ground/80 dark:border-dark-grid-strong";
            if open.get() { format!("{base} open") } else { base.to_string() }
        }>
            <div class="mb-8">
                <p class="font-grotesk text-xl font-medium tracking-wide text-ink dark:text-dark-ink">"Amith Shetty"</p>
                <p class="text-sm text-ink-soft dark:text-dark-ink-soft font-grotesk">"Software Engineer"</p>
            </div>
            <nav class="space-y-1" aria-label="Main navigation">
                {nav_items}
                <A
                    href="/blog"
                    attr:class=move || {
                        if path.get().starts_with("/blog") { "sidebar-link sidebar-link-active" } else { "sidebar-link" }
                    }
                >
                    "Blog"
                </A>
                <div class="pl-3 mt-1">{categories}</div>
                <ToolsNav/>
            </nav>
        </aside>
    }
}

#[component]
pub fn CategoryPills(current_category: String) -> impl IntoView {
    let all_active = current_category == "all";
    let category_items = data::CATEGORIES
        .iter()
        .map(|(slug, name)| {
            let slug = (*slug).to_string();
            let name = (*name).to_string();
            let active = current_category == slug;
            let count = data::category_count(&slug).to_string();
            let href = format!("/blog?category={slug}");
            view! {
                <A
                    href=href
                    attr:class=if active { "pill pill-active" } else { "pill" }
                >
                    {name} " " <span class="pill-count">"(" {count} ")"</span>
                </A>
            }
        })
        .collect_view();

    view! {
        <div class="category-filters flex flex-wrap gap-3 mt-8 mb-10">
            <A
                href="/blog"
                attr:class=if all_active { "pill pill-active" } else { "pill" }
            >
                "All " <span class="pill-count">"(" {data::posts().len().to_string()} ")"</span>
            </A>
            {category_items}
        </div>
    }
}

#[component]
pub fn BlogPostCard(post: data::Post, #[prop(optional)] featured_card: bool) -> impl IntoView {
    let category_name = data::category_name(&post.category);
    let reading = data::reading_time(&post.content);
    let href = format!("/blog/{}/{}", post.category, post.slug);
    let card_class = if featured_card {
        "card-featured group relative"
    } else {
        "card p-6 group relative"
    };
    let description_class = if featured_card {
        "text-ink-soft dark:text-dark-ink-soft mt-2 text-lg"
    } else {
        "text-ink-soft dark:text-dark-ink-soft mt-2"
    };
    let show_badge = post.featured || featured_card;
    let title = post.title.clone();
    let date = post.date.clone();

    view! {
        <article class=card_class>
            <A href=href attr:class="absolute inset-0 z-10 block" attr:aria-label=title.clone()>{()}</A>
            <div class="flex items-center gap-3 mb-3">
                <span class="eyebrow-hand-sm">{category_name}</span>
                <span class="text-grid-strong dark:text-dark-grid-strong">"\u{2022}"</span>
                <time class="font-mono text-sm text-ink-soft dark:text-dark-ink-soft">{date}</time>
                <span class="text-grid-strong dark:text-dark-grid-strong">"\u{2022}"</span>
                <span class="reading-time">{reading}</span>
                {show_badge.then(|| view! { <span class="badge badge-accent">"Featured"</span> })}
            </div>
            <h3 class="font-serif text-xl text-ink dark:text-dark-ink group-hover:text-accent dark:group-hover:text-dark-accent transition-colors">
                {post.title.clone()}
            </h3>
            <p class=description_class>{post.description.clone()}</p>
        </article>
    }
}

#[component]
pub fn BlogListing(category: String, category_name: String) -> impl IntoView {
    let filtered: Vec<data::Post> = if category == "all" {
        data::posts().clone()
    } else {
        data::posts()
            .iter()
            .filter(|p| p.category == category)
            .cloned()
            .collect()
    };

    let empty = filtered.is_empty();
    let empty_all = category == "all";
    let empty_title = if empty_all {
        "No posts published yet."
    } else {
        "No posts in this category yet."
    };
    let empty_copy = if empty_all {
        "Posts will appear here as they are written. The sidebar shows the categories they will land in."
    } else {
        "Categories fill in as posts are published. Browse every post to see what exists today."
    };
    let cards = filtered
        .into_iter()
        .map(|post| view! { <BlogPostCard post=post/> })
        .collect_view();

    view! {
        <>
            <h1 class="page-heading text-ink dark:text-dark-ink">{category_name}</h1>
            <CategoryPills current_category=category/>
            <div class="space-y-6">
                {if empty {
                    view! {
                        <div class="empty-state">
                            <p class="empty-state-title">{empty_title}</p>
                            <p class="empty-state-copy">{empty_copy}</p>
                            {(!empty_all).then(|| view! {
                                <A href="/blog" attr:class="ghost-cta">"Browse all posts"</A>
                            })}
                        </div>
                    }
                    .into_any()
                } else {
                    cards.into_any()
                }}
            </div>
        </>
    }
}
