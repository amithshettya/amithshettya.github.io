use leptos::prelude::*;
use leptos_router::components::A;
use leptos_router::hooks::use_location;

#[component]
pub fn ToolsNav() -> impl IntoView {
    let location = use_location();
    let path = Signal::derive(move || location.pathname.get());
    let leetcode_active = Signal::derive(move || path.get() == "/tools/leetcode");
    let rewards_active = Signal::derive(move || {
        path.get() == "/tools/rewire" || path.get() == "/tools/habits"
    });

    view! {
        <div class="tools-nav-block">
            <A href="/tools/leetcode" attr:class="sidebar-group-label tools-group-label">
                "Tools"
            </A>
            <A
                href="/tools/leetcode"
                attr:class=move || {
                    if leetcode_active.get() {
                        "sidebar-link sidebar-link-active"
                    } else {
                        "sidebar-link"
                    }
                }
            >
                "Leetcode ELO"
            </A>
            <A
                href="/tools/rewire"
                attr:class=move || {
                    if rewards_active.get() {
                        "sidebar-link sidebar-link-active"
                    } else {
                        "sidebar-link"
                    }
                }
            >
                "Reward rewire"
            </A>
        </div>
    }
}
