use leptos::prelude::*;

/// An icon from `misc::icons` (the markup of an SVG file). `size` is in pixels at 100 % UI scale.
#[component]
pub fn Icon(#[prop(into)] svg: String, #[prop(default = 18)] size: u32) -> impl IntoView {
    let rem = format!("{:.3}rem", size as f32 / 12.0);
    view! { <span class="icon" aria-hidden="true" style=format!("width:{rem};height:{rem}") inner_html=svg></span> }
}
