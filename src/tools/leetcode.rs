use std::cmp::Ordering;
use std::collections::HashMap;

use leptos::prelude::*;
#[cfg(feature = "hydrate")]
use leptos::task::spawn_local;
use serde::Deserialize;

use super::auth::{SignOutLink, ToolAuthGate, ToolUserChip, ToolsAuthProvider};
use super::model::ProblemProgress;
#[cfg(feature = "hydrate")]
use super::model::{LeetcodeState, ProgressUpdate, SettingsUpdate};

#[cfg(feature = "hydrate")]
use super::api::{get_json, send_json};

const RATING_WINDOW: f64 = 25.0;
const RATING_MIN: u32 = 1100;
const RATING_MAX: u32 = 3100;
const RATING_STEP: u32 = 25;

#[derive(Clone, Debug, PartialEq, Deserialize)]
struct Problem {
    id: u32,
    rating: f64,
    title: String,
    slug: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Filter {
    All,
    Unsolved,
    NeedsRevision,
    Solved,
    Revised,
}

impl Filter {
    fn label(self) -> &'static str {
        match self {
            Self::All => "All",
            Self::Unsolved => "Unsolved",
            Self::NeedsRevision => "Needs revision",
            Self::Solved => "Solved",
            Self::Revised => "Revised",
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Stats {
    band: usize,
    solved: usize,
    needs_revision: usize,
    revised: usize,
    unsolved: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum GraphRange {
    Day,
    Week,
    Month,
    Year,
}

impl GraphRange {
    fn label(self) -> &'static str {
        match self {
            Self::Day => "Day",
            Self::Week => "Week",
            Self::Month => "Month",
            Self::Year => "Year",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct ChartBar {
    label: String,
    count: usize,
    tooltip: String,
}

#[component]
pub fn LeetCodePage() -> impl IntoView {
    view! {
        <ToolsAuthProvider>
            <ToolAuthGate>
                {move || view! { <LeetCodeTracker/> }}
            </ToolAuthGate>
        </ToolsAuthProvider>
    }
}

#[component]
fn LeetCodeTracker() -> impl IntoView {
    let catalog = RwSignal::new(None::<Vec<Problem>>);
    let progress = RwSignal::new(HashMap::<u32, ProblemProgress>::new());
    let target = RwSignal::new(2000u32);
    let filter = RwSignal::new(Filter::All);
    let search = RwSignal::new(String::new());
    let loaded = RwSignal::new(false);
    let load_error = RwSignal::new(None::<String>);
    let action_error = RwSignal::new(None::<String>);
    let visible_limit = RwSignal::new(25usize);
    let graph_range = RwSignal::new(GraphRange::Week);

    #[cfg(feature = "hydrate")]
    {
        let catalog_signal = catalog;
        let progress_signal = progress;
        let target_signal = target;
        let loaded_signal = loaded;
        let error_signal = load_error;

        Effect::new(move |_| {
            spawn_local(async move {
                let catalog_result: Result<Vec<Problem>, String> =
                    get_json("/leetcode-problems.json").await;
                let state_result: Result<LeetcodeState, String> =
                    get_json("/api/leetcode").await;

                match (catalog_result, state_result) {
                    (Ok(items), Ok(state)) => {
                        target_signal.set(state.target_rating);
                        progress_signal.set(
                            state
                                .progress
                                .into_iter()
                                .map(|progress| (progress.problem_id, progress))
                                .collect(),
                        );
                        catalog_signal.set(Some(items));
                    }
                    (Err(error), _) | (_, Err(error)) => error_signal.set(Some(error)),
                }

                loaded_signal.set(true);
            });
        });
    }

    let band = Memo::new(move |_| {
        let Some(items) = catalog.get() else {
            return Vec::new();
        };
        let target = target.get() as f64;
        let mut band: Vec<Problem> = items
            .into_iter()
            .filter(|problem| {
                problem.rating >= target && problem.rating < target + RATING_WINDOW
            })
            .collect();

        band.sort_by(|left, right| {
            left.rating
                .partial_cmp(&right.rating)
                .unwrap_or(Ordering::Equal)
                .then_with(|| left.id.cmp(&right.id))
        });
        band
    });

    let stats = Memo::new(move |_| stats_for(&band.get(), &progress.get()));
    let chart = Memo::new(move |_| chart_for(graph_range.get(), &progress.get()));
    let chart_max = Memo::new(move |_| {
        chart
            .get()
            .iter()
            .map(|bar| bar.count)
            .max()
            .unwrap_or(1)
            .max(1)
    });
    let chart_total = Memo::new(move |_| {
        chart
            .get()
            .iter()
            .map(|bar| bar.count)
            .sum::<usize>()
    });
    let filtered = Memo::new(move |_| {
        let current_filter = filter.get();
        let needle = search.get().trim().to_lowercase();
        let progress_map = progress.get();

        band.get()
            .into_iter()
            .filter(|problem| {
                let item = progress_map.get(&problem.id);
                let solved = item.and_then(|progress| progress.solved_on.as_ref()).is_some();
                let revised = item
                    .and_then(|progress| progress.revised_on.as_ref())
                    .is_some();

                let matches_filter = match current_filter {
                    Filter::All => true,
                    Filter::Unsolved => !solved,
                    Filter::NeedsRevision => solved && !revised,
                    Filter::Solved => solved,
                    Filter::Revised => revised,
                };

                if !matches_filter {
                    return false;
                }

                needle.is_empty()
                    || problem.title.to_lowercase().contains(&needle)
                    || problem.id.to_string().contains(&needle)
            })
            .collect::<Vec<_>>()
    });

    let on_target_input = move |event| {
        let value = event_target_value(&event)
            .parse::<u32>()
            .unwrap_or(2000);
        target.set(value);
        visible_limit.set(25);
        action_error.set(None);
    };

    let on_target_commit = move |event| {
        let value = event_target_value(&event)
            .parse::<u32>()
            .unwrap_or(2000);
        target.set(value);
        visible_limit.set(25);
        action_error.set(None);

        #[cfg(feature = "hydrate")]
        {
            let error_signal = action_error;
            spawn_local(async move {
                let body = SettingsUpdate {
                    target_rating: value,
                };
                if let Err(error) = send_json::<SettingsUpdate, _>(
                    "PUT",
                    "/api/leetcode/settings",
                    &body,
                )
                .await
                {
                    error_signal.set(Some(error));
                }
            });
        }
    };

    #[cfg(feature = "hydrate")]
    {
        let listener = window_event_listener(leptos::ev::scroll, move |_| {
            let Some(window) = web_sys::window() else {
                return;
            };
            let scroll_y = window.scroll_y().unwrap_or(0.0);
            let viewport = window
                .inner_height()
                .ok()
                .and_then(|height| height.as_f64())
                .unwrap_or(0.0);
            let page_height = window
                .document()
                .and_then(|document| document.document_element())
                .map(|element| element.scroll_height() as f64)
                .unwrap_or(0.0);

            if page_height > 0.0 && scroll_y + viewport >= page_height - 320.0 {
                let total = filtered.get_untracked().len();
                let current = visible_limit.get_untracked();
                if current < total {
                    visible_limit.set((current + 25).min(total));
                }
            }
        });

        on_cleanup(move || listener.remove());
    }

    view! {
        <section class="tool-page">
            <div class="tool-topbar">
                <ToolUserChip/>
                <SignOutLink next="/tools/leetcode".to_string()/>
            </div>

            <header class="tool-header">
                <div>
                    <h1 class="page-heading">
                        "Leetcode " <span class="tool-heading-suffix">"ELO"</span>
                    </h1>
                </div>
            </header>

            <div class="tool-chart">
                <div class="tool-chart-head">
                    <div class="tool-chart-summary">
                        <span class="tool-stat-value">{move || chart_total.get()}</span>
                        <span class="tool-stat-label">"Solved"</span>
                    </div>
                    <div class="tool-chart-tabs">
                        {[
                            GraphRange::Day,
                            GraphRange::Week,
                            GraphRange::Month,
                            GraphRange::Year,
                        ]
                            .into_iter()
                            .map(|range| {
                                view! {
                                    <button
                                        type="button"
                                        class=move || {
                                            if graph_range.get() == range {
                                                "tool-time-pill tool-time-pill-active"
                                            } else {
                                                "tool-time-pill"
                                            }
                                        }
                                        on:click=move |_| graph_range.set(range)
                                    >
                                        {range.label()}
                                    </button>
                                }
                            })
                            .collect_view()}
                    </div>
                </div>

                <div class="tool-chart-bars">
                    {move || {
                        let max = chart_max.get();
                        chart
                            .get()
                            .into_iter()
                            .map(|bar| {
                                let percent = if max == 0 {
                                    0.0
                                } else {
                                    (bar.count as f64 / max as f64) * 100.0
                                };
                                let height = if bar.count > 0 {
                                    percent.max(6.0)
                                } else {
                                    0.0
                                };
                                view! {
                                    <div class="tool-chart-column" title=bar.tooltip>
                                        <span class="tool-chart-count">{bar.count}</span>
                                        <div class="tool-chart-bar-wrap">
                                            <div
                                                class="tool-chart-bar"
                                                style=format!("height: {height:.1}%")
                                            ></div>
                                        </div>
                                        <span class="tool-chart-label">{bar.label}</span>
                                    </div>
                                }
                            })
                            .collect_view()
                    }}
                </div>
            </div>

            <div class="tool-stats">
                <div class="tool-stat">
                    <span class="tool-stat-value">{move || stats.get().band}</span>
                    <span class="tool-stat-label">"In target band"</span>
                </div>
                <div class="tool-stat">
                    <span class="tool-stat-value">{move || stats.get().solved}</span>
                    <span class="tool-stat-label">"Solved in band"</span>
                </div>
                <div class="tool-stat tool-stat-needs">
                    <span class="tool-stat-value">{move || stats.get().needs_revision}</span>
                    <span class="tool-stat-label">"Needs revision in band"</span>
                </div>
                <div class="tool-stat tool-stat-revised">
                    <span class="tool-stat-value">{move || stats.get().revised}</span>
                    <span class="tool-stat-label">"Revised in band"</span>
                </div>
            </div>

            <div class="tool-toolbar">
                <div class="tool-filters">
                    {move || {
                        let counts = stats.get();
                        let items = [
                            (Filter::All, counts.band),
                            (Filter::Unsolved, counts.unsolved),
                            (Filter::NeedsRevision, counts.needs_revision),
                            (Filter::Solved, counts.solved),
                            (Filter::Revised, counts.revised),
                        ];

                        items
                            .into_iter()
                            .map(|(value, count)| {
                                let active = filter.get() == value;
                                view! {
                                    <button
                                        type="button"
                                        class=if active { "pill pill-active" } else { "pill" }
                                        on:click=move |_| {
                                            filter.set(value);
                                            visible_limit.set(25);
                                        }
                                    >
                                        {value.label()} " " <span class="pill-count">"(" {count} ")"</span>
                                    </button>
                                }
                            })
                            .collect_view()
                    }}
                </div>

                <div class="tool-toolbar-right">
                    <label class="tool-rating-slider">
                        <span class="tool-rating-slider-head">
                            <span>"ELO target"</span>
                            <span class="tool-rating-slider-value">
                                {move || format!(
                                    "{}–{}",
                                    target.get(),
                                    target.get() + RATING_STEP
                                )}
                            </span>
                        </span>
                        <input
                            type="range"
                            min=RATING_MIN.to_string()
                            max=RATING_MAX.to_string()
                            step=RATING_STEP.to_string()
                            prop:value=move || target.get().to_string()
                            on:input=on_target_input
                            on:change=on_target_commit
                        />
                        <span class="tool-rating-slider-range">
                            <span>{RATING_MIN.to_string()}</span>
                            <span>{RATING_MAX.to_string()}</span>
                        </span>
                    </label>
                    <input
                        class="tool-search"
                        type="search"
                        placeholder="Search problems…"
                        prop:value=move || search.get()
                        on:input=move |event| {
                            search.set(event_target_value(&event));
                            visible_limit.set(25);
                        }
                    />
                </div>
            </div>

            <Show when=move || action_error.get().is_some() fallback=|| ()>
                <p class="tool-form-error">{move || action_error.get().unwrap_or_default()}</p>
            </Show>

            <div class="tool-list-head">
                <span>
                    {move || {
                        let total = filtered.get().len();
                        let shown = total.min(visible_limit.get());
                        format!(
                            "{} of {} problems · rated {}–{}",
                            shown,
                            total,
                            target.get() as i64,
                            target.get() as i64 + RATING_STEP as i64
                        )
                    }}
                </span>
                <span>"Ratings from zerotrac / leetcode_problem_rating"</span>
            </div>

            <div class="tool-question-list">
                {move || {
                    if !loaded.get() {
                        return view! {
                            <div class="tool-empty">
                                <p class="tool-empty-title">"Loading the problem catalog…"</p>
                                <p>"The rating dataset has a few thousand problems. This only takes a moment."</p>
                            </div>
                        }
                        .into_any();
                    }

                    if let Some(error) = load_error.get() {
                        return view! {
                            <div class="tool-empty">
                                <p class="tool-empty-title">"Could not load Leetcode data."</p>
                                <p>{error}</p>
                            </div>
                        }
                        .into_any();
                    }

                    let items = filtered.get();
                    if items.is_empty() {
                        view! {
                            <div class="tool-empty">
                                <p class="tool-empty-title">"No problems in this view."</p>
                                <p>"Try another rating or filter."</p>
                            </div>
                        }
                        .into_any()
                    } else {
                        items
                            .into_iter()
                            .take(visible_limit.get())
                            .map(|problem| {
                                problem_row(
                                    problem,
                                    progress,
                                    action_error,
                                )
                            })
                            .collect_view()
                            .into_any()
                    }
                }}
            </div>

            {move || {
                let total = filtered.get().len();
                (total > visible_limit.get()).then(|| {
                    view! {
                        <div class="tool-load-more">
                            <button
                                type="button"
                                class="tool-btn tool-btn-secondary"
                                on:click=move |_| visible_limit.update(|limit| *limit += 25)
                            >
                                "Show more"
                            </button>
                            <span>
                                {move || format!(
                                    "{} of {} shown",
                                    visible_limit.get().min(total),
                                    total
                                )}
                            </span>
                        </div>
                    }
                })
            }}

            <p class="tool-source">
                "Problem ratings are from "
                <a href="https://zerotrac.github.io/leetcode_problem_rating/" target="_blank" rel="noopener">
                    "zerotrac's LeetCode ELO dataset"
                </a>
                ". Problems link to LeetCode."
            </p>
        </section>
    }
}

fn problem_row(
    problem: Problem,
    progress: RwSignal<HashMap<u32, ProblemProgress>>,
    action_error: RwSignal<Option<String>>,
) -> AnyView {
    let id = problem.id;
    let rating = problem.rating;
    let title = problem.title.clone();
    let href = format!("https://leetcode.com/problems/{}/", problem.slug);
    let current = progress.get().get(&id).cloned();
    let solved_on = current
        .as_ref()
        .and_then(|progress| progress.solved_on.clone());
    let revised_on = current
        .as_ref()
        .and_then(|progress| progress.revised_on.clone());
    let solved_display = solved_on
        .as_deref()
        .map(display_stamp)
        .unwrap_or_else(|| "—".to_string());
    let revised_display = revised_on
        .as_deref()
        .map(display_stamp)
        .unwrap_or_else(|| "—".to_string());
    let (status_label, status_class, status_detail) =
        status_for(solved_on.as_deref(), revised_on.as_deref());

    let primary_action = if solved_on.is_none() {
        let revised_for_click = revised_on.clone();
        view! {
            <button
                type="button"
                class="tool-btn tool-btn-primary tool-btn-small"
                on:click=move |_| {
                    let date = now_stamp();
                    set_progress(progress, action_error, id, Some(date), revised_for_click.clone());
                }
            >
                "Mark solved"
            </button>
        }
        .into_any()
    } else if revised_on.is_none() {
        let solved_for_click = solved_on.clone();
        view! {
            <button
                type="button"
                class="tool-btn tool-btn-primary tool-btn-small"
                on:click=move |_| {
                    let date = now_stamp();
                    set_progress(progress, action_error, id, solved_for_click.clone(), Some(date));
                }
            >
                "Mark revised"
            </button>
        }
        .into_any()
    } else {
        let solved_for_click = solved_on.clone();
        view! {
            <button
                type="button"
                class="tool-btn tool-btn-ghost tool-btn-small"
                on:click=move |_| {
                    set_progress(progress, action_error, id, solved_for_click.clone(), None);
                }
            >
                "Undo revise"
            </button>
        }
        .into_any()
    };

    let is_solved = solved_on.is_some();
    let undo_solve_action = view! {
        <button
            type="button"
            class="tool-btn tool-btn-undo tool-btn-small"
            disabled=move || !is_solved
            on:click=move |_| undo_solve(progress, action_error, id)
        >
            "Undo solve"
        </button>
    };

    view! {
        <article class="tool-question">
            <div class="tool-q-main">
                <span class="tool-q-number">{format!("#{id}")}</span>
                <div class="tool-q-body">
                    <div class="tool-q-title-row">
                        <a class="tool-q-title tool-q-link" href=href target="_blank" rel="noopener">
                            {title}
                        </a>
                        <span class=format!("tool-diff {}", rating_class(rating))>
                            {format!("{rating:.0}")}
                        </span>
                    </div>
                </div>
            </div>

            <div class="tool-dates">
                <div class="tool-date">
                    <span class="tool-date-label">"Solved"</span>
                    <span class="tool-date-value">{solved_display}</span>
                </div>
                <div class="tool-date">
                    <span class="tool-date-label">"Revised"</span>
                    <span class="tool-date-value">{revised_display}</span>
                </div>
            </div>

            <div class="tool-status-col">
                <span class=format!("tool-status {status_class}")>{status_label}</span>
                <span class="tool-status-detail">{status_detail}</span>
            </div>

            <div class="tool-row-actions">
                {primary_action}
                {undo_solve_action}
            </div>
        </article>
    }
    .into_any()
}

fn undo_solve(
    progress: RwSignal<HashMap<u32, ProblemProgress>>,
    action_error: RwSignal<Option<String>>,
    problem_id: u32,
) {
    set_progress(progress, action_error, problem_id, None, None);
}

fn set_progress(
    progress: RwSignal<HashMap<u32, ProblemProgress>>,
    action_error: RwSignal<Option<String>>,
    problem_id: u32,
    solved_on: Option<String>,
    revised_on: Option<String>,
) {
    #[cfg(feature = "hydrate")]
    let previous = progress.get_untracked().get(&problem_id).cloned();
    let next = ProblemProgress {
        problem_id,
        solved_on: solved_on.clone(),
        revised_on: revised_on.clone(),
    };

    progress.update(|items| {
        if next.solved_on.is_none() && next.revised_on.is_none() {
            items.remove(&problem_id);
        } else {
            items.insert(problem_id, next);
        }
    });
    action_error.set(None);

    #[cfg(feature = "hydrate")]
    {
        spawn_local(async move {
            let body = ProgressUpdate {
                solved_on,
                revised_on,
            };
            let result = send_json::<serde_json::Value, _>(
                "PATCH",
                &format!("/api/leetcode/progress/{problem_id}"),
                &body,
            )
            .await;

            if let Err(error) = result {
                progress.update(|items| match previous {
                    Some(previous) => {
                        items.insert(problem_id, previous);
                    }
                    None => {
                        items.remove(&problem_id);
                    }
                });
                action_error.set(Some(error));
            }
        });
    }
}

fn stats_for(
    band: &[Problem],
    progress: &HashMap<u32, ProblemProgress>,
) -> Stats {
    let mut stats = Stats {
        band: band.len(),
        ..Stats::default()
    };

    for problem in band {
        let item = progress.get(&problem.id);
        let solved = item.and_then(|progress| progress.solved_on.as_ref()).is_some();
        let revised = item
            .and_then(|progress| progress.revised_on.as_ref())
            .is_some();

        if !solved {
            stats.unsolved += 1;
        }
        if solved {
            stats.solved += 1;
        }
        if solved && !revised {
            stats.needs_revision += 1;
        }
        if revised {
            stats.revised += 1;
        }
    }

    stats
}

fn status_for(
    solved_on: Option<&str>,
    revised_on: Option<&str>,
) -> (&'static str, &'static str, &'static str) {
    if solved_on.is_none() {
        ("Unsolved", "tool-status-unsolved", "Not attempted")
    } else if revised_on.is_none() {
        (
            "Needs revision",
            "tool-status-needs",
            "Solved, not revised",
        )
    } else {
        ("Revised", "tool-status-revised", "Revision done")
    }
}

fn rating_class(rating: f64) -> &'static str {
    if rating < 1300.0 {
        "tool-diff-easy"
    } else if rating < 1700.0 {
        "tool-diff-medium"
    } else {
        "tool-diff-hard"
    }
}

fn now_stamp() -> String {
    #[cfg(feature = "hydrate")]
    {
        let date = js_sys::Date::new_0();
        format!(
            "{:04}-{:02}-{:02} {:02}:{:02}",
            date.get_full_year(),
            date.get_month() + 1,
            date.get_date(),
            date.get_hours(),
            date.get_minutes()
        )
    }

    #[cfg(not(feature = "hydrate"))]
    {
        "2026-01-01 00:00".to_string()
    }
}

#[cfg(feature = "hydrate")]
const MONTH_NAMES: [&str; 12] = [
    "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
];

#[cfg(feature = "hydrate")]
fn date_at_offset(days_ago: u32) -> (String, String) {
    let date = js_sys::Date::new_0();
    date.set_time(date.get_time() - days_ago as f64 * 86_400_000.0);
    (
        format!(
            "{:04}-{:02}-{:02}",
            date.get_full_year(),
            date.get_month() + 1,
            date.get_date()
        ),
        format!("{:02}/{:02}", date.get_month() + 1, date.get_date()),
    )
}

#[cfg(not(feature = "hydrate"))]
fn date_at_offset(_days_ago: u32) -> (String, String) {
    (String::new(), String::new())
}

#[cfg(feature = "hydrate")]
fn month_at_offset(months_ago: u32) -> (String, String) {
    let now = js_sys::Date::new_0();
    let year = now.get_full_year() as i32;
    let month = now.get_month() as i32;
    let total = year * 12 + month - months_ago as i32;
    let year = total.div_euclid(12);
    let month = total.rem_euclid(12);
    (
        format!("{year:04}-{:02}", month + 1),
        MONTH_NAMES[month as usize].to_string(),
    )
}

#[cfg(not(feature = "hydrate"))]
fn month_at_offset(_months_ago: u32) -> (String, String) {
    (String::new(), String::new())
}

fn date_part(value: &str) -> &str {
    value.get(..10).unwrap_or(value)
}

fn display_stamp(value: &str) -> String {
    let Some((date, time)) = value.split_once(' ') else {
        return value.to_string();
    };
    let Some((hour, minute)) = time.split_once(':') else {
        return value.to_string();
    };
    let Ok(hour) = hour.parse::<u32>() else {
        return value.to_string();
    };
    let suffix = if hour < 12 { "AM" } else { "PM" };
    let hour = match hour % 12 {
        0 => 12,
        hour => hour,
    };
    format!("{date} {hour}:{minute} {suffix}")
}

fn hour_of(value: &str) -> usize {
    value
        .get(11..13)
        .and_then(|hour| hour.parse::<usize>().ok())
        .filter(|hour| *hour < 24)
        .unwrap_or(0)
}

fn chart_for(range: GraphRange, progress: &HashMap<u32, ProblemProgress>) -> Vec<ChartBar> {
    let solved: Vec<&str> = progress
        .values()
        .filter_map(|item| item.solved_on.as_deref())
        .collect();

    match range {
        GraphRange::Day => {
            let (today, _) = date_at_offset(0);
            (0..24)
                .map(|hour| {
                    let count = solved
                        .iter()
                        .filter(|value| date_part(value) == today && hour_of(value) == hour)
                        .count();
                    let label = match hour {
                        0 => "12 AM",
                        6 => "6 AM",
                        12 => "12 PM",
                        18 => "6 PM",
                        _ => "",
                    };
                    ChartBar {
                        label: label.to_string(),
                        count,
                        tooltip: format!("{count} solved at {hour:02}:00"),
                    }
                })
                .collect()
        }
        GraphRange::Week => (0..7)
            .rev()
            .map(|days_ago| {
                let (key, label) = date_at_offset(days_ago);
                let count = solved
                    .iter()
                    .filter(|value| date_part(value) == key)
                    .count();
                ChartBar {
                    label,
                    count,
                    tooltip: format!("{count} solved on {key}"),
                }
            })
            .collect(),
        GraphRange::Month => (0..4)
            .rev()
            .map(|week| {
                let start_days_ago = week * 7 + 6;
                let end_days_ago = week * 7;
                let (start_key, start_label) = date_at_offset(start_days_ago);
                let (end_key, _) = date_at_offset(end_days_ago);
                let count = solved
                    .iter()
                    .filter(|value| {
                        let date = date_part(value);
                        date >= start_key.as_str() && date <= end_key.as_str()
                    })
                    .count();
                ChartBar {
                    label: start_label,
                    count,
                    tooltip: format!("{count} solved ({start_key} to {end_key})"),
                }
            })
            .collect(),
        GraphRange::Year => (0..12)
            .rev()
            .map(|months_ago| {
                let (key, label) = month_at_offset(months_ago);
                let count = solved
                    .iter()
                    .filter(|value| date_part(value).starts_with(&key))
                    .count();
                ChartBar {
                    label,
                    count,
                    tooltip: format!("{count} solved in {key}"),
                }
            })
            .collect(),
    }
}
