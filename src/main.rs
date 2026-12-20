use leptos::prelude::*;

#[component]
fn App() -> impl IntoView {
    let (scale, set_scale) = signal(1.0_f64);

    view! {
        <div
            class="card"
            style:transform=move || format!("scale({})", scale.get())
        >
            <h2>"Běží to na Leptosu!"</h2>
            <p>"Stránka je momentálně ve výstavbě"</p>
            <button on:click=move |_| set_scale.update(|s| *s = if *s > 1.0 { 1.0 } else { 1.15 })>
                "Spustit plynulou animaci"
            </button>
        </div>
    }
}

fn main() {
    mount_to_body(App);
}
