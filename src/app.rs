use leptos::prelude::*;
use leptos_meta::{provide_meta_context, Meta, Stylesheet, Title};
#[cfg(feature = "ssr")]
use leptos_meta::MetaTags;
use leptos_router::components::{Route, Router, Routes, A};
use leptos_router::hooks::{use_params_map, use_query_map};
use leptos_router::path;

use crate::components::*;
use crate::data;
use crate::tools::{LeetCodePage, RewirePage};

#[component]
pub fn App() -> impl IntoView {
    provide_meta_context();

    #[cfg(feature = "hydrate")]
    init_theme();

    view! {
        <Stylesheet id="leptos" href="/app.css"/>
        <Title text="Amith Shetty | Software Engineer"/>
        <Meta name="description" content="Amith Shetty - Software engineer working on networking and distributed systems."/>
        <Router>
            <Layout>
                <Routes fallback=NotFound>
                    <Route path=path!("/") view=HomePage/>
                    <Route path=path!("/about") view=AboutPage/>
                    <Route path=path!("/blog") view=BlogIndexPage/>
                    <Route path=path!("/blog/:category") view=BlogCategoryPage/>
                    <Route path=path!("/blog/:category/:slug") view=BlogPostPage/>
                    <Route path=path!("/tools/leetcode") view=LeetCodePage/>
                    <Route path=path!("/tools/rewire") view=RewirePage/>
                    <Route path=path!("/tools/habits") view=RewirePage/>
                </Routes>
            </Layout>
        </Router>
    }
}

#[cfg(feature = "ssr")]
pub fn shell(options: LeptosOptions) -> impl IntoView {
    view! {
        <!DOCTYPE html>
        <html lang="en">
            <head>
                <meta charset="utf-8"/>
                <meta name="viewport" content="width=device-width, initial-scale=1.0"/>
                <link rel="icon" href="/favicon.ico" sizes="32x32"/>
                <link rel="icon" type="image/svg+xml" href="/favicon.svg"/>
                <link rel="apple-touch-icon" href="/apple-touch-icon.png"/>
                <AutoReload options=options.clone()/>
                <HydrationScripts options=options.clone()/>
                <MetaTags/>
                <script>
                    "(function(){var q=new URLSearchParams(location.search).get('tool-style');var v=q||'editorial';document.documentElement.setAttribute('data-tool-style',v);})();"
                </script>
            </head>
            <body>
                <App/>
            </body>
        </html>
    }
}

#[component]
fn Layout(children: Children) -> impl IntoView {
    let menu_open = RwSignal::new(false);
    provide_context(menu_open);

    view! {
        <a href="#main-content" class="skip-to-content">"Skip to content"</a>
        <MobileMenuButton/>
        <DarkModeToggle/>
        <div class="flex min-h-screen relative">
            <Sidebar/>
            <main id="main-content" class="flex-1 p-8 min-w-0 max-w-[1080px] mx-auto">
                {children()}
            </main>
        </div>
    }
}

#[component]
fn HomePage() -> impl IntoView {
    let featured: Vec<data::Post> = data::posts()
        .iter()
        .filter(|p| p.featured)
        .cloned()
        .collect();
    let has_featured = !featured.is_empty();

    view! {
        <section class="mb-16">
            <h1 class="hero-heading text-ink dark:text-dark-ink">
                {"Hello, I'm"}{" "}
                <span class="hero-name text-accent dark:text-dark-accent">"Amith"</span>
            </h1>
            <div class="prose dark:text-dark-ink mt-8">
                <p>"I'm a software engineer trying to build a better internet."</p>
                <p>"I currently work at Cloudflare, where I build two products: Magic WAN, which connects private networks, and Magic Transit, which blocks DDoS attacks from the internet."</p>
            </div>
            <div class="flex flex-wrap items-center gap-3 mt-8">
                <a href="/assets/resume.pdf" download="resume.pdf" class="star-cta">
                    <svg class="w-4 h-4" viewBox="0 0 24 24" width="15" height="15" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">
                        <path d="M21 15v4a2 2 0 01-2 2H5a2 2 0 01-2-2v-4"/>
                        <polyline points="7 10 12 15 17 10"/>
                        <line x1="12" y1="15" x2="12" y2="3"/>
                    </svg>
                    <span>"Resume"</span>
                </a>
                <a href="https://www.linkedin.com/in/amithshettya/" target="_blank" rel="noopener" class="star-cta">
                    <svg class="w-4 h-4" viewBox="0 0 24 24" width="15" height="15" fill="currentColor">
                        <path d="M20.447 20.452h-3.554v-5.569c0-1.328-.027-3.037-1.852-3.037-1.853 0-2.136 1.445-2.136 2.939v5.667H9.351V9h3.414v1.561h.046c.477-.9 1.637-1.85 3.37-1.85 3.601 0 4.267 2.37 4.267 5.455v6.286zM5.337 7.433a2.062 2.062 0 01-2.063-2.065 2.064 2.064 0 112.063 2.065zm1.782 13.019H3.555V9h3.564v11.452zM22.225 0H1.771C.792 0 0 .774 0 1.729v20.542C0 23.227.792 24 1.771 24h20.451C23.2 24 24 23.227 24 22.271V1.729C24 .774 23.2 0 22.222 0h.003z"/>
                    </svg>
                    <span>"LinkedIn"</span>
                </a>
                <a href="https://github.com/amithshettya" target="_blank" rel="noopener" class="star-cta">
                    <svg class="w-4 h-4" viewBox="0 0 16 16" width="15" height="15" aria-hidden="true">
                        <path fill="currentColor" fill-rule="evenodd" clip-rule="evenodd" d="M8 0C3.58.0.0 3.58.0 8c0 3.54 2.29 6.53 5.47 7.59.4.07.55-.17.55-.38.0-.19-.01-.82-.01-1.49-2.01.37-2.53-.49-2.69-.94-.09-.23-.48-.94-.82-1.13-.28-.15-.68-.52-.01-.53.63-.01 1.08.58 1.23.82.72 1.21 1.87.87 2.33.66.07-.52.28-.87.51-1.07-1.78-.2-3.64-.89-3.64-3.95.0-.87.31-1.59.82-2.15-.08-.2-.36-1.02.08-2.12.0.0.67-.21 2.2.82.64-.18 1.32-.27 2-.27s1.36.09 2 .27c1.53-1.04 2.2-.82 2.2-.82.44 1.1.16 1.92.08 2.12.51.56.82 1.27.82 2.15.0 3.07-1.87 3.75-3.65 3.95.29.25.54.73.54 1.48.0 1.07-.01 1.93-.01 2.2.0.21.15.46.55.38A8.01 8.01.0 0016 8c0-4.42-3.58-8-8-8z"/>
                    </svg>
                    <span>"GitHub"</span>
                </a>
            </div>
        </section>

        {has_featured.then(|| view! {
            <section class="mt-20 mb-16">
                <div class="space-y-4">
                    {featured.into_iter().map(|post| view! { <BlogPostCard post=post featured_card=true/> }).collect_view()}
                </div>
            </section>
        })}
    }
}

#[component]
fn AboutPage() -> impl IntoView {
    const TECH_TAGS: &[&str] = &[
        "C", "C++", "Rust", "Go", "Python", "eBPF", "BGP", "IPsec", "GRE", "Kafka",
        "PostgreSQL",
    ];

    let tags = TECH_TAGS
        .iter()
        .chain(TECH_TAGS.iter())
        .map(|t| (*t).to_string())
        .collect::<Vec<_>>();

    view! {
        <h1 class="page-heading text-ink dark:text-dark-ink">"About Me"</h1>

        <div class="prose dark:text-dark-ink mt-8">
            <p class="mb-4">
                "I'm a software engineer, and I spend most of my time trying to understand systems. Some are small, like the logic inside a processor. Some are as large as the public internet, where no single person can understand how the whole system behaves."
            </p>
            <p class="mb-4">
                "The range is what interests me. At one end, a gate does exactly what its rules say, every time. At the other, you have large systems full of dependencies, where behavior emerges from the pieces working together."
            </p>
            <p class="mb-4">
                "I like taking systems like that and breaking them into pieces I can reason about, without losing the behavior of the whole. I'd like to build a simple mental model that helps me predict how these complex systems behave."
            </p>
            <p class="mb-4">
                "That interest has taken me through distributed systems, databases, networking, operating systems, and computer architecture, with a side quest into economics, physics, and math. What I enjoy most is taking an idea from one of those fields and using it to solve a problem in another."
            </p>
        </div>

        <h2 class="section-heading mt-12 mb-6">"Beyond the screen"</h2>
        <div class="prose dark:text-dark-ink">
            <p class="mb-4">
                "Away from the screen, I play chess, hike, travel, and run. I work out a few times a week, mostly trying to stay consistent and not beat up my body."
            </p>
            <p class="mb-4">
                "I want to build things that give people time back and make a messy world a little easier to navigate."
            </p>
        </div>

        <h2 class="section-heading mt-12 mb-6">"Technologies"</h2>

        <div class="marquee-wrap relative overflow-hidden rounded-lg border border-grid-strong dark:border-dark-grid-strong">
            <div class="marquee-track flex gap-4 py-4">
                {tags.into_iter().map(|tech| view! {
                    <span class="marquee-tag shrink-0 font-mono text-sm text-accent dark:text-dark-accent px-4 py-2 rounded-full border border-accent/15 dark:border-dark-accent/15 bg-accent/5 dark:bg-dark-accent/5">
                        {tech}
                    </span>
                }).collect_view()}
            </div>
            <div class="pointer-events-none absolute inset-y-0 left-0 w-16 bg-gradient-to-r from-ground dark:from-dark-ground to-transparent z-10"></div>
            <div class="pointer-events-none absolute inset-y-0 right-0 w-16 bg-gradient-to-l from-ground dark:from-dark-ground to-transparent z-10"></div>
        </div>
    }
}

#[component]
fn BlogIndexPage() -> impl IntoView {
    let query = use_query_map();
    let category = query
        .read()
        .get("category")
        .filter(|c| !c.is_empty())
        .unwrap_or_else(|| "all".to_string());
    let name = if category == "all" {
        "Blog".to_string()
    } else {
        data::category_name(&category)
    };

    view! { <BlogListing category=category category_name=name/> }
}

#[component]
fn BlogCategoryPage() -> impl IntoView {
    let params = use_params_map();
    let category = params.read().get("category").unwrap_or_default();
    let name = data::category_name(&category);

    view! { <BlogListing category=category category_name=name/> }
}

#[component]
fn BlogPostPage() -> AnyView {
    let params = use_params_map();
    let category = params.read().get("category").unwrap_or_default();
    let slug = params.read().get("slug").unwrap_or_default();

    let Some(post) = data::post(&category, &slug) else {
        return view! {
            <div class="prose dark:text-dark-ink">
                <p>"Post not found."</p>
                <A href="/blog" attr:class="text-accent dark:text-dark-accent">"\u{2190} Back to blog"</A>
            </div>
        }
        .into_any();
    };

    let reading_time = data::reading_time(&post.content);
    let index = data::post_index(&category, &slug).unwrap_or(0);
    let prev = if index < data::posts().len() - 1 {
        Some(data::posts()[index + 1].clone())
    } else {
        None
    };
    let next = if index > 0 {
        Some(data::posts()[index - 1].clone())
    } else {
        None
    };

    let prev_link = prev.map(|p| {
        let href = format!("/blog/{}/{}", p.category, p.slug);
        view! {
            <A href=href>
                <span class="dir">"\u{2190} Previous"</span>
                {p.title}
            </A>
        }
    });
    let next_link = next.map(|p| {
        let href = format!("/blog/{}/{}", p.category, p.slug);
        view! {
            <A href=href>
                <span class="dir">"Next \u{2192}"</span>
                {p.title}
            </A>
        }
    });

    view! {
        <article class="prose" data-page-title=post.title.clone()>
            <div class="flex items-center gap-3 mb-4">
                <span class="eyebrow-hand-sm">{post.category.clone()}</span>
                <span class="text-grid-strong dark:text-dark-grid-strong">"\u{2022}"</span>
                <time class="font-mono text-sm text-ink-soft dark:text-dark-ink-soft">{post.date.clone()}</time>
                <span class="text-grid-strong dark:text-dark-grid-strong">"\u{2022}"</span>
                <span class="reading-time">{reading_time}</span>
            </div>
            <h1>{post.title.clone()}</h1>
            <div inner_html=post.content.clone()></div>

            {(prev_link.is_some() || next_link.is_some()).then(|| view! {
                <nav class="docs-prevnext" aria-label="Previous/next post">
                    <div>{prev_link}</div>
                    <div style="text-align: right">{next_link}</div>
                </nav>
            })}
        </article>
    }
    .into_any()
}

#[component]
fn NotFound() -> impl IntoView {
    view! { <p>"Not Found"</p> }
}
