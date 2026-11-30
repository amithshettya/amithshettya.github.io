use std::time::Duration;

use leptos::prelude::*;
#[cfg(feature = "hydrate")]
use leptos::task::spawn_local;
use serde::{Deserialize, Serialize};

use super::auth::{AuthState, SignOutLink, ToolAuthGate, ToolUserChip, ToolsAuthProvider};
use super::model::RewireState;
#[cfg(feature = "hydrate")]
use super::model::RewardChange;

#[cfg(feature = "hydrate")]
use super::api::{get_json, send_json};

const WORK_OPTIONS: &[u32] = &[1, 5, 10, 15, 20, 30, 45, 60];
const REWARD_OPTIONS: &[u32] = &[1, 5, 10, 15, 20, 30, 45, 60];
const MULTIPLIERS: &[f64] = &[0.5, 1.0, 1.5, 2.0];

const WORK_TIMER_PREFIX: &str = "rewire.work-timer:";
const REWARD_TIMER_PREFIX: &str = "rewire.reward-timer:";

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
struct StoredTimer {
    duration_minutes: u32,
    remaining_secs: u32,
    running: bool,
    ends_at_ms: f64,
    session_id: String,
    multiplier: f64,
}

#[cfg(feature = "hydrate")]
fn now_ms() -> f64 {
    js_sys::Date::now()
}

#[cfg(not(feature = "hydrate"))]
fn now_ms() -> f64 {
    0.0
}

#[cfg(feature = "hydrate")]
fn new_session_id() -> String {
    uuid::Uuid::new_v4().to_string()
}

#[cfg(not(feature = "hydrate"))]
fn new_session_id() -> String {
    String::new()
}

#[cfg(feature = "hydrate")]
fn local_storage() -> Option<web_sys::Storage> {
    web_sys::window()?.local_storage().ok()?
}

#[cfg(feature = "hydrate")]
fn save_timer(key: &str, timer: &StoredTimer) {
    if let Some(storage) = local_storage() {
        if let Ok(json) = serde_json::to_string(timer) {
            let _ = storage.set_item(key, &json);
        }
    }
}

#[cfg(not(feature = "hydrate"))]
fn save_timer(_key: &str, _timer: &StoredTimer) {}

#[cfg(feature = "hydrate")]
fn load_timer(key: &str) -> Option<StoredTimer> {
    let storage = local_storage()?;
    let json = storage.get_item(key).ok()??;
    serde_json::from_str(&json).ok()
}

#[cfg(feature = "hydrate")]
fn clear_timer(key: &str) {
    if let Some(storage) = local_storage() {
        let _ = storage.remove_item(key);
    }
}

#[cfg(not(feature = "hydrate"))]
fn clear_timer(_key: &str) {}

#[component]
pub fn RewirePage() -> impl IntoView {
    view! {
        <ToolsAuthProvider>
            <ToolAuthGate>
                {move || view! { <RewireTracker/> }}
            </ToolAuthGate>
        </ToolsAuthProvider>
    }
}

#[component]
fn RewireTracker() -> impl IntoView {
    let auth = expect_context::<AuthState>();
    let user_key = auth
        .user
        .get_untracked()
        .map(|user| user.sub)
        .unwrap_or_else(|| "anonymous".to_string());
    let work_timer_key = RwSignal::new(format!("{WORK_TIMER_PREFIX}{user_key}"));
    let reward_timer_key = RwSignal::new(format!("{REWARD_TIMER_PREFIX}{user_key}"));

    let state = RwSignal::new(None::<RewireState>);
    let loaded = RwSignal::new(false);
    let load_error = RwSignal::new(None::<String>);
    let action_error = RwSignal::new(None::<String>);
    let work_success = RwSignal::new(None::<String>);
    let reward_success = RwSignal::new(None::<String>);

    let work_duration = RwSignal::new(15u32);
    let multiplier = RwSignal::new(1.0f64);
    let work_remaining = RwSignal::new(15 * 60u32);
    let work_running = RwSignal::new(false);
    let work_interval = RwSignal::new(None::<IntervalHandle>);
    let work_session_id = RwSignal::new(String::new());
    let work_ends_at = RwSignal::new(0.0f64);

    let reward_duration = RwSignal::new(15u32);
    let reward_remaining = RwSignal::new(15 * 60u32);
    let reward_running = RwSignal::new(false);
    let reward_interval = RwSignal::new(None::<IntervalHandle>);
    let reward_session_id = RwSignal::new(String::new());
    let reward_ends_at = RwSignal::new(0.0f64);

    let work_reward = Memo::new(move |_| {
        (work_duration.get() as f64 * multiplier.get()).round() as u32
    });
    let work_display = Memo::new(move |_| {
        let seconds = work_remaining.get();
        format!("{:02}:{:02}", seconds / 60, seconds % 60)
    });
    let work_percent = Memo::new(move |_| {
        let total = (work_duration.get() * 60).max(1);
        let left = work_remaining.get().min(total);
        ((total - left) as f64 / total as f64) * 100.0
    });
    let reward_display = Memo::new(move |_| {
        let seconds = reward_remaining.get();
        format!("{:02}:{:02}", seconds / 60, seconds % 60)
    });
    let reward_percent = Memo::new(move |_| {
        let total = (reward_duration.get() * 60).max(1);
        let left = reward_remaining.get().min(total);
        ((total - left) as f64 / total as f64) * 100.0
    });

    #[cfg(feature = "hydrate")]
    {
        let state_signal = state;
        let loaded_signal = loaded;
        let error_signal = load_error;

        Effect::new(move |_| {
            spawn_local(async move {
                match get_json::<RewireState>("/api/rewire").await {
                    Ok(next) => state_signal.set(Some(next)),
                    Err(error) => error_signal.set(Some(error)),
                }
                loaded_signal.set(true);
            });
        });
    }

    on_cleanup(move || {
        if let Some(handle) = work_interval.get_untracked() {
            handle.clear();
        }
        if let Some(handle) = reward_interval.get_untracked() {
            handle.clear();
        }
    });

    let start_work = move |_| {
        if work_running.get_untracked() {
            return;
        }

        let duration = work_duration.get_untracked();
        let total = duration * 60;
        let was_zero = work_remaining.get_untracked() == 0;
        let remaining = if was_zero {
            total
        } else {
            work_remaining.get_untracked()
        };
        work_remaining.set(remaining);

        let existing_session = work_session_id.get_untracked();
        let session = if was_zero || existing_session.is_empty() {
            new_session_id()
        } else {
            existing_session
        };
        let ends_at = now_ms() + remaining as f64 * 1000.0;
        let multiplier_value = multiplier.get_untracked();

        work_session_id.set(session.clone());
        work_ends_at.set(ends_at);
        work_running.set(true);
        action_error.set(None);
        work_success.set(None);
        persist_work(
            &work_timer_key.get_untracked(),
            duration,
            multiplier_value,
            remaining,
            true,
            ends_at,
            &session,
        );

        start_countdown(work_remaining, work_running, work_interval, move || {
            let session = work_session_id.get_untracked();
            persist_work(&work_timer_key.get_untracked(), duration, multiplier_value, 0, false, 0.0, &session);
            work_ends_at.set(0.0);

            #[cfg(feature = "hydrate")]
            {
                let minutes = (duration as f64 * multiplier_value).round() as u32;
                complete_work(
                    state,
                    work_success,
                    action_error,
                    work_timer_key.get_untracked(),
                    work_session_id,
                    duration,
                    multiplier_value,
                    minutes,
                );
            }
        });
    };

    let start_reward = move |_| {
        if reward_running.get_untracked() {
            return;
        }

        let duration = reward_duration.get_untracked();
        let total = duration * 60;
        let was_zero = reward_remaining.get_untracked() == 0;
        let remaining = if was_zero {
            total
        } else {
            reward_remaining.get_untracked()
        };
        reward_remaining.set(remaining);

        let existing_session = reward_session_id.get_untracked();
        let session = if was_zero || existing_session.is_empty() {
            new_session_id()
        } else {
            existing_session
        };
        let ends_at = now_ms() + remaining as f64 * 1000.0;

        reward_session_id.set(session.clone());
        reward_ends_at.set(ends_at);
        reward_running.set(true);
        action_error.set(None);
        reward_success.set(None);
        persist_reward(&reward_timer_key.get_untracked(), duration, remaining, true, ends_at, &session);

        start_countdown(reward_remaining, reward_running, reward_interval, move || {
            let session = reward_session_id.get_untracked();
            persist_reward(&reward_timer_key.get_untracked(), duration, 0, false, 0.0, &session);
            reward_ends_at.set(0.0);

            #[cfg(feature = "hydrate")]
            {
                complete_reward(
                    state,
                    reward_success,
                    action_error,
                    reward_timer_key.get_untracked(),
                    reward_session_id,
                    duration,
                );
            }
        });
    };

    let pause_work = move |_| {
        if let Some(handle) = work_interval.get_untracked() {
            handle.clear();
        }
        work_interval.set(None);
        let remaining = if work_running.get_untracked() {
            let ends_at = work_ends_at.get_untracked();
            if ends_at > 0.0 {
                (((ends_at - now_ms()) / 1000.0).ceil() as i64).max(0) as u32
            } else {
                work_remaining.get_untracked()
            }
        } else {
            work_remaining.get_untracked()
        };
        work_running.set(false);
        work_remaining.set(remaining);
        work_ends_at.set(0.0);
        persist_work(
            &work_timer_key.get_untracked(),
            work_duration.get_untracked(),
            multiplier.get_untracked(),
            remaining,
            false,
            0.0,
            &work_session_id.get_untracked(),
        );
    };

    let reset_work = move |_| {
        if let Some(handle) = work_interval.get_untracked() {
            handle.clear();
        }
        work_interval.set(None);
        work_running.set(false);
        work_remaining.set(work_duration.get_untracked() * 60);
        work_ends_at.set(0.0);
        work_session_id.set(String::new());
        clear_timer(&work_timer_key.get_untracked());
        work_success.set(None);
    };

    let pause_reward = move |_| {
        if let Some(handle) = reward_interval.get_untracked() {
            handle.clear();
        }
        reward_interval.set(None);
        let remaining = if reward_running.get_untracked() {
            let ends_at = reward_ends_at.get_untracked();
            if ends_at > 0.0 {
                (((ends_at - now_ms()) / 1000.0).ceil() as i64).max(0) as u32
            } else {
                reward_remaining.get_untracked()
            }
        } else {
            reward_remaining.get_untracked()
        };
        reward_running.set(false);
        reward_remaining.set(remaining);
        reward_ends_at.set(0.0);
        persist_reward(
            &reward_timer_key.get_untracked(),
            reward_duration.get_untracked(),
            remaining,
            false,
            0.0,
            &reward_session_id.get_untracked(),
        );
    };

    let reset_reward = move |_| {
        if let Some(handle) = reward_interval.get_untracked() {
            handle.clear();
        }
        reward_interval.set(None);
        reward_running.set(false);
        reward_remaining.set(reward_duration.get_untracked() * 60);
        reward_ends_at.set(0.0);
        reward_session_id.set(String::new());
        clear_timer(&reward_timer_key.get_untracked());
        reward_success.set(None);
    };

    let select_work_duration = move |minutes: u32| {
        if work_running.get_untracked() {
            return;
        }
        work_duration.set(minutes);
        work_remaining.set(minutes * 60);
        work_ends_at.set(0.0);
        work_session_id.set(String::new());
        clear_timer(&work_timer_key.get_untracked());
        work_success.set(None);
    };

    let select_reward_duration = move |minutes: u32| {
        if reward_running.get_untracked() {
            return;
        }
        reward_duration.set(minutes);
        reward_remaining.set(minutes * 60);
        reward_ends_at.set(0.0);
        reward_session_id.set(String::new());
        clear_timer(&reward_timer_key.get_untracked());
        reward_success.set(None);
    };

    let select_multiplier = move |value: f64| {
        if work_running.get_untracked() {
            return;
        }
        multiplier.set(value);
        let session = work_session_id.get_untracked();
        if !session.is_empty() {
            persist_work(
                &work_timer_key.get_untracked(),
                work_duration.get_untracked(),
                value,
                work_remaining.get_untracked(),
                false,
                0.0,
                &session,
            );
        }
    };

    #[cfg(feature = "hydrate")]
    {
        if let Some(stored) = load_timer(&work_timer_key.get_untracked()) {
            work_duration.set(stored.duration_minutes);
            multiplier.set(stored.multiplier);
            work_session_id.set(stored.session_id.clone());
            let left = if stored.running {
                (((stored.ends_at_ms - now_ms()) / 1000.0).ceil() as i64).max(0) as u32
            } else {
                stored.remaining_secs
            };
            work_remaining.set(left);

            if stored.running && left > 0 {
                work_ends_at.set(stored.ends_at_ms);
                let duration = stored.duration_minutes;
                let multiplier_value = stored.multiplier;
                let minutes = (duration as f64 * multiplier_value).round() as u32;
                start_countdown(work_remaining, work_running, work_interval, move || {
                    let session = work_session_id.get_untracked();
                    persist_work(&work_timer_key.get_untracked(), duration, multiplier_value, 0, false, 0.0, &session);
                    work_ends_at.set(0.0);
                    complete_work(
                        state,
                        work_success,
                        action_error,
                        work_timer_key.get_untracked(),
                        work_session_id,
                        duration,
                        multiplier_value,
                        minutes,
                    );
                });
            } else if left == 0 && !stored.session_id.is_empty() {
                work_running.set(false);
                work_ends_at.set(0.0);
                persist_work(
                    &work_timer_key.get_untracked(),
                    stored.duration_minutes,
                    stored.multiplier,
                    0,
                    false,
                    0.0,
                    &stored.session_id,
                );
                let minutes = (stored.duration_minutes as f64 * stored.multiplier).round() as u32;
                complete_work(
                    state,
                    work_success,
                    action_error,
                    work_timer_key.get_untracked(),
                    work_session_id,
                    stored.duration_minutes,
                    stored.multiplier,
                    minutes,
                );
            } else if left == 0 {
                work_remaining.set(stored.duration_minutes * 60);
                clear_timer(&work_timer_key.get_untracked());
            }
        }

        if let Some(stored) = load_timer(&reward_timer_key.get_untracked()) {
            reward_duration.set(stored.duration_minutes);
            reward_session_id.set(stored.session_id.clone());
            let left = if stored.running {
                (((stored.ends_at_ms - now_ms()) / 1000.0).ceil() as i64).max(0) as u32
            } else {
                stored.remaining_secs
            };
            reward_remaining.set(left);

            if stored.running && left > 0 {
                reward_ends_at.set(stored.ends_at_ms);
                let duration = stored.duration_minutes;
                start_countdown(reward_remaining, reward_running, reward_interval, move || {
                    let session = reward_session_id.get_untracked();
                    persist_reward(&reward_timer_key.get_untracked(), duration, 0, false, 0.0, &session);
                    reward_ends_at.set(0.0);
                    complete_reward(
                        state,
                        reward_success,
                        action_error,
                        reward_timer_key.get_untracked(),
                        reward_session_id,
                        duration,
                    );
                });
            } else if left == 0 && !stored.session_id.is_empty() {
                reward_running.set(false);
                reward_ends_at.set(0.0);
                persist_reward(
                    &reward_timer_key.get_untracked(),
                    stored.duration_minutes,
                    0,
                    false,
                    0.0,
                    &stored.session_id,
                );
                complete_reward(
                    state,
                    reward_success,
                    action_error,
                    reward_timer_key.get_untracked(),
                    reward_session_id,
                    stored.duration_minutes,
                );
            } else if left == 0 {
                reward_remaining.set(stored.duration_minutes * 60);
                clear_timer(&reward_timer_key.get_untracked());
            }
        }
    }

    view! {
        <section class="tool-page">
            <div class="tool-topbar">
                <ToolUserChip/>
                <SignOutLink next="/tools/rewire".to_string()/>
            </div>

            <header class="tool-header">
                <div>
                    <h1 class="page-heading">
                        "Reward " <span class="tool-heading-suffix">"rewire"</span>
                    </h1>
                </div>
            </header>

            <div class="tool-rewire-balance">
                <div>
                    <span class="tool-stat-label">"Remaining rewards"</span>
                    <span class=move || {
                        let balance = state.get().map(|state| state.balance).unwrap_or(0);
                        if balance < 0 {
                            "tool-balance-value tool-balance-negative"
                        } else {
                            "tool-balance-value"
                        }
                    }>
                        {move || state.get().map(|state| state.balance).unwrap_or(0)}
                        <span class="tool-wallet-unit">" min"</span>
                    </span>
                </div>
            </div>

            <div class="tool-rewire-grid">
                <div class="tool-timer-card card">
                    <div class="tool-rewire-section-head">
                        <h2 class="tool-section-title">"Focus"</h2>
                        <div class="tool-multiplier">
                            <span class="tool-multiplier-label">"Multiplier"</span>
                            <div class="tool-multiplier-pills">
                                {MULTIPLIERS
                                    .iter()
                                    .map(|value| {
                                        let value = *value;
                                        view! {
                                            <button
                                                type="button"
                                                class=move || {
                                                    if multiplier.get() == value {
                                                        "tool-time-pill tool-time-pill-active"
                                                    } else {
                                                        "tool-time-pill"
                                                    }
                                                }
                                                disabled=move || work_running.get()
                                                on:click=move |_| select_multiplier(value)
                                            >
                                                {format!("{}x", multiplier_label(value))}
                                            </button>
                                        }
                                    })
                                    .collect_view()}
                            </div>
                        </div>
                    </div>

                    <div class="tool-time-pills">
                        <span class="tool-time-pills-label">"Minutes"</span>
                        <div class="tool-time-pills-row">
                            {WORK_OPTIONS
                                .iter()
                                .map(|minutes| {
                                    let minutes = *minutes;
                                    view! {
                                        <button
                                            type="button"
                                            class=move || {
                                                if work_duration.get() == minutes {
                                                    "tool-time-pill tool-time-pill-active"
                                                } else {
                                                    "tool-time-pill"
                                                }
                                            }
                                            disabled=move || work_running.get()
                                            on:click=move |_| select_work_duration(minutes)
                                        >
                                            {minutes}
                                        </button>
                                    }
                                })
                                .collect_view()}
                        </div>
                    </div>

                    <div class="tool-timer-display">{move || work_display.get()}</div>
                    <div class="tool-timer-track">
                        <div
                            class="tool-timer-fill"
                            style=move || format!("width: {:.1}%", work_percent.get())
                        ></div>
                    </div>
                    <p class="tool-timer-meta">
                        {move || format!(
                            "{} min × {}x = {} min reward",
                            work_duration.get(),
                            multiplier_label(multiplier.get()),
                            work_reward.get()
                        )}
                    </p>

                    <div class="tool-timer-controls">
                        {move || {
                            if work_running.get() {
                                view! {
                                    <button type="button" class="tool-btn tool-btn-primary" on:click=pause_work>
                                        "Pause"
                                    </button>
                                }
                                .into_any()
                            } else {
                                let total = work_duration.get() * 60;
                                let left = work_remaining.get();
                                let label = if left > 0 && left < total {
                                    "Resume"
                                } else if left == 0 {
                                    "Start again"
                                } else {
                                    "Start"
                                };
                                view! {
                                    <button type="button" class="tool-btn tool-btn-primary" on:click=start_work>
                                        {label}
                                    </button>
                                }
                                .into_any()
                            }
                        }}
                        <button type="button" class="tool-btn tool-btn-secondary" on:click=reset_work>
                            "Reset"
                        </button>
                    </div>

                    {move || {
                        work_success
                            .get()
                            .map(|message| view! { <p class="tool-success">{message}</p> })
                    }}
                </div>

                <div class="tool-spend-card card">
                    <div class="tool-rewire-section-head">
                        <h2 class="tool-section-title">"Devour"</h2>
                    </div>

                    <div class="tool-time-pills">
                        <span class="tool-time-pills-label">"Minutes"</span>
                        <div class="tool-time-pills-row">
                            {REWARD_OPTIONS
                                .iter()
                                .map(|minutes| {
                                    let minutes = *minutes;
                                    view! {
                                        <button
                                            type="button"
                                            class=move || {
                                                if reward_duration.get() == minutes {
                                                    "tool-time-pill tool-time-pill-active"
                                                } else {
                                                    "tool-time-pill"
                                                }
                                            }
                                            disabled=move || reward_running.get()
                                            on:click=move |_| select_reward_duration(minutes)
                                        >
                                            {minutes}
                                        </button>
                                    }
                                })
                                .collect_view()}
                        </div>
                    </div>

                    <div class="tool-timer-display">{move || reward_display.get()}</div>
                    <div class="tool-timer-track">
                        <div
                            class="tool-timer-fill"
                            style=move || format!("width: {:.1}%", reward_percent.get())
                        ></div>
                    </div>

                    <div class="tool-timer-controls">
                        {move || {
                            if reward_running.get() {
                                view! {
                                    <button type="button" class="tool-btn tool-btn-primary" on:click=pause_reward>
                                        "Pause"
                                    </button>
                                }
                                .into_any()
                            } else {
                                let total = reward_duration.get() * 60;
                                let left = reward_remaining.get();
                                let label = if left > 0 && left < total {
                                    "Resume"
                                } else {
                                    "Start"
                                };
                                view! {
                                    <button type="button" class="tool-btn tool-btn-primary" on:click=start_reward>
                                        {label}
                                    </button>
                                }
                                .into_any()
                            }
                        }}
                        <button type="button" class="tool-btn tool-btn-secondary" on:click=reset_reward>
                            "Reset"
                        </button>
                    </div>

                    {move || {
                        reward_success
                            .get()
                            .map(|message| view! { <p class="tool-success">{message}</p> })
                    }}
                </div>
            </div>

            <Show when=move || action_error.get().is_some() fallback=|| ()>
                <p class="tool-form-error">{move || action_error.get().unwrap_or_default()}</p>
            </Show>

            <div class="tool-activity-card card">
                <div class="tool-rewire-section-head">
                    <h2 class="tool-section-title">"Reward ledger"</h2>
                    <span class="tool-form-meta">
                        {move || format!("{} entries", state.get().map(|state| state.entries.len()).unwrap_or(0))}
                    </span>
                </div>

                <div class="tool-reward-list">
                    {move || {
                        if !loaded.get() {
                            return view! { <p class="tool-hint">"Loading…"</p> }.into_any();
                        }
                        if let Some(error) = load_error.get() {
                            return view! { <p class="tool-form-error">{error}</p> }.into_any();
                        }
                        let Some(state) = state.get() else {
                            return view! { <p class="tool-hint">"Loading…"</p> }.into_any();
                        };
                        if state.entries.is_empty() {
                            return view! {
                                <p class="tool-hint">"Completed focus sessions will show up here."</p>
                            }
                            .into_any();
                        }
                        state
                            .entries
                            .into_iter()
                            .take(12)
                            .map(|entry| {
                                let sign = if entry.kind == "spend" { "−" } else { "+" };
                                view! {
                                    <div class="tool-reward-row">
                                        <span class="tool-reward-label">
                                            {if entry.kind == "spend" { "Spent" } else { "Earned" }}
                                        </span>
                                        <span class="tool-reward-reason">{entry.reason}</span>
                                        <span class=if entry.kind == "spend" {
                                            "tool-reward-amount tool-reward-spend"
                                        } else {
                                            "tool-reward-amount"
                                        }>
                                            {format!("{sign}{} min", entry.minutes)}
                                        </span>
                                    </div>
                                }
                            })
                            .collect_view()
                            .into_any()
                    }}
                </div>
            </div>
        </section>
    }
}

fn start_countdown(
    remaining: RwSignal<u32>,
    running: RwSignal<bool>,
    interval: RwSignal<Option<IntervalHandle>>,
    on_finish: impl Fn() + Clone + 'static,
) {
    running.set(true);
    let handle = set_interval_with_handle(
        move || {
            let left = remaining.get_untracked();
            if left == 0 {
                return;
            }

            if left <= 1 {
                remaining.set(0);
                running.set(false);
                if let Some(handle) = interval.get_untracked() {
                    handle.clear();
                }
                interval.set(None);
                on_finish.clone()();
            } else {
                remaining.set(left - 1);
            }
        },
        Duration::from_secs(1),
    );

    match handle {
        Ok(handle) => interval.set(Some(handle)),
        Err(_) => running.set(false),
    }
}

fn multiplier_label(value: f64) -> String {
    if value.fract() == 0.0 {
        format!("{value:.0}")
    } else {
        format!("{value:.1}")
    }
}

fn persist_work(
    key: &str,
    duration: u32,
    multiplier: f64,
    remaining: u32,
    running: bool,
    ends_at_ms: f64,
    session_id: &str,
) {
    save_timer(
        key,
        &StoredTimer {
            duration_minutes: duration,
            remaining_secs: remaining,
            running,
            ends_at_ms,
            session_id: session_id.to_string(),
            multiplier,
        },
    );
}

fn persist_reward(
    key: &str,
    duration: u32,
    remaining: u32,
    running: bool,
    ends_at_ms: f64,
    session_id: &str,
) {
    save_timer(
        key,
        &StoredTimer {
            duration_minutes: duration,
            remaining_secs: remaining,
            running,
            ends_at_ms,
            session_id: session_id.to_string(),
            multiplier: 1.0,
        },
    );
}

#[cfg(feature = "hydrate")]
fn complete_work(
    state: RwSignal<Option<RewireState>>,
    success: RwSignal<Option<String>>,
    error: RwSignal<Option<String>>,
    timer_key: String,
    session_id_signal: RwSignal<String>,
    duration: u32,
    multiplier: f64,
    minutes: u32,
) {
    let session_id = session_id_signal.get_untracked();
    spawn_local(async move {
        let change = RewardChange {
            minutes,
            reason: Some(format!(
                "Focus timer ({} min × {}x)",
                duration,
                multiplier_label(multiplier)
            )),
            session_id: (!session_id.is_empty()).then_some(session_id.clone()),
        };

        match send_json::<RewireState, _>("POST", "/api/rewire/earn", &change).await {
            Ok(next) => {
                state.set(Some(next));
                success.set(Some(format!("Focus timer reward: +{minutes} min.")));
                session_id_signal.set(String::new());
                clear_timer(&timer_key);
            }
            Err(error_message) => error.set(Some(error_message)),
        }
    });
}

#[cfg(feature = "hydrate")]
fn complete_reward(
    state: RwSignal<Option<RewireState>>,
    success: RwSignal<Option<String>>,
    error: RwSignal<Option<String>>,
    timer_key: String,
    session_id_signal: RwSignal<String>,
    minutes: u32,
) {
    let session_id = session_id_signal.get_untracked();
    spawn_local(async move {
        let change = RewardChange {
            minutes,
            reason: Some(format!("Reward timer ({minutes} min)")),
            session_id: (!session_id.is_empty()).then_some(session_id.clone()),
        };

        match send_json::<RewireState, _>("POST", "/api/rewire/spend", &change).await {
            Ok(next) => {
                state.set(Some(next));
                success.set(Some(format!("Used {minutes} min of reward time.")));
                session_id_signal.set(String::new());
                clear_timer(&timer_key);
            }
            Err(error_message) => error.set(Some(error_message)),
        }
    });
}
