use dioxus::prelude::*;

fn main() {
    dioxus::launch(|| {
        rsx! {
            div { "Hello, world!" }
        }
    })
}
