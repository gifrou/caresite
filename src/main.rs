use leptos::prelude::*;

#[component]
fn Greeting() -> impl IntoView {
    view! {
        <h2>"Stránka je ve výstavbě."</h2>
    }
}

#[component]
fn App() -> impl IntoView {
    view! {
        <Greeting />
    }
}

fn main() {
    mount_to_body(App);
}
