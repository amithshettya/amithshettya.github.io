use leptos::prelude::*;
#[cfg(feature = "hydrate")]
use leptos::task::spawn_local;
use leptos_router::hooks::use_location;
use serde::Deserialize;

#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct AuthUser {
    pub sub: String,
    pub email: String,
    pub name: String,
    #[serde(default)]
    pub picture: Option<String>,
}

#[derive(Clone, Copy)]
pub struct AuthState {
    pub user: RwSignal<Option<AuthUser>>,
    pub loaded: RwSignal<bool>,
}

#[component]
pub fn ToolsAuthProvider(children: ChildrenFn) -> impl IntoView {
    let auth = AuthState {
        user: RwSignal::new(None),
        loaded: RwSignal::new(false),
    };
    provide_context(auth);

    #[cfg(feature = "hydrate")]
    {
        let user = auth.user;
        let loaded = auth.loaded;

        Effect::new(move |_| {
            spawn_local(async move {
                match fetch_me().await {
                    Ok(current) => user.set(current),
                    Err(_) => user.set(None),
                }
                loaded.set(true);
            });
        });
    }

    children()
}

#[component]
pub fn ToolAuthGate(children: ChildrenFn) -> impl IntoView {
    let auth = expect_context::<AuthState>();
    let location = use_location();
    let next = Signal::derive(move || {
        let path = location.pathname.get();
        if path.is_empty() {
            "/tools/leetcode".to_string()
        } else {
            path
        }
    });
    let content = children.clone();

    view! {
        {move || {
            if !auth.loaded.get() {
                view! { <ToolsLoading/> }.into_any()
            } else if auth.user.get().is_none() {
                view! { <SignInCard next=next.get()/> }.into_any()
            } else {
                content().into_any()
            }
        }}
    }
}

#[component]
pub fn ToolUserChip() -> impl IntoView {
    let auth = expect_context::<AuthState>();

    view! {
        {move || {
            auth.user.get().map(|user| {
                let initial = user
                    .name
                    .chars()
                    .next()
                    .unwrap_or('?')
                    .to_uppercase()
                    .next()
                    .unwrap_or('?');

                view! {
                    <div class="tool-user">
                        <span class="tool-avatar">{initial.to_string()}</span>
                        <span class="tool-user-meta">
                            <strong>{user.name.clone()}</strong>
                            <span>{user.email.clone()}</span>
                        </span>
                    </div>
                }
            })
        }}
    }
}

#[component]
pub fn SignOutLink(next: String) -> impl IntoView {
    let href = format!("/auth/logout?next={next}");

    view! {
        <a class="tool-signout" href=href rel="external">
            "Sign out"
        </a>
    }
}

#[component]
fn SignInCard(next: String) -> impl IntoView {
    let href = format!("/auth/google?next={next}");

    view! {
        <div class="tool-auth-wrap">
            <div class="tool-auth-card card">
                <h2 class="tool-auth-title">"Sign in to keep your progress"</h2>
                <p class="tool-auth-copy">
                    "Use your Google account. Your questions, revisions, and rewards stay private to you."
                </p>
                <a class="tool-google-btn" href=href rel="external">
                    <svg viewBox="0 0 48 48" aria-hidden="true">
                        <path fill="#EA4335" d="M24 9.5c3.54 0 6.71 1.22 9.21 3.6l6.85-6.85C35.9 2.38 30.47 0 24 0 14.62 0 6.51 5.38 2.56 13.22l7.98 6.19C12.43 13.72 17.74 9.5 24 9.5z"/>
                        <path fill="#4285F4" d="M46.98 24.55c0-1.57-.15-3.09-.38-4.55H24v9.02h12.94c-.58 2.96-2.26 5.48-4.78 7.18l7.73 6c4.51-4.18 7.09-10.36 7.09-17.65z"/>
                        <path fill="#FBBC05" d="M10.53 28.59A14.5 14.5 0 0 1 9.77 24c0-1.59.27-3.13.76-4.59l-7.98-6.19A23.94 23.94 0 0 0 0 24c0 3.88.93 7.54 2.56 10.78l7.97-6.19z"/>
                        <path fill="#34A853" d="M24 48c6.48 0 11.93-2.13 15.89-5.81l-7.73-6c-2.15 1.45-4.92 2.3-8.16 2.3-6.26 0-11.57-4.22-13.47-9.91l-7.98 6.19C6.51 42.62 14.62 48 24 48z"/>
                    </svg>
                    <span>"Continue with Google"</span>
                </a>
                <p class="tool-auth-note">"One sign-in. Your session stays valid for 30 days."</p>
            </div>
        </div>
    }
}

#[component]
fn ToolsLoading() -> impl IntoView {
    view! {
        <div class="tool-auth-wrap">
            <div class="tool-loading">
                <span class="tool-loading-dot"></span>
                <span>"Loading your workspace…"</span>
            </div>
        </div>
    }
}

#[cfg(feature = "hydrate")]
async fn fetch_me() -> Result<Option<AuthUser>, String> {
    use gloo_net::http::Request;

    #[derive(Deserialize)]
    struct MeResponse {
        user: Option<AuthUser>,
    }

    let response = Request::get("/api/me")
        .send()
        .await
        .map_err(|error| error.to_string())?;

    if !response.ok() {
        return Err(format!("request failed with {}", response.status()));
    }

    let body: MeResponse = response.json().await.map_err(|error| error.to_string())?;
    Ok(body.user)
}
