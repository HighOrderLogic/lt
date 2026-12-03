use console_error_panic_hook::set_once;
use console_log::init_with_level;
use leptos::prelude::*;
use leptos_meta::Html;
use leptos_router::{
  NavigateOptions,
  components::{A, Outlet, ParentRoute, Route, Router, Routes},
  hooks::{use_location, use_navigate, use_params},
  params::Params,
  path,
};
use log::Level;
use wasm_bindgen::{closure::Closure, prelude::*};

const BASE: &str = "/lt";
const THEME_KEY: &str = "theme";

#[derive(Clone, Copy)]
enum Theme {
  Light,
  Dark,
  System,
}

impl Theme {
  fn cycle(self) -> Self {
    match self {
      Self::Light => Self::Dark,
      Self::Dark => Self::System,
      Self::System => Self::Light,
    }
  }
}

fn system_prefers_dark() -> bool {
  window()
    .match_media("(prefers-color-scheme: dark)")
    .ok()
    .flatten()
    .is_some_and(|m| m.matches())
}

#[derive(Debug, Clone, Copy)]
struct ThemeState {
  current: RwSignal<Theme>,
  system_dark: RwSignal<bool>,
}

impl ThemeState {
  fn init() -> Self {
    let state = Self {
      current: RwSignal::new(
        window()
          .local_storage()
          .ok()
          .flatten()
          .and_then(|s| s.get_item(THEME_KEY).ok().flatten())
          .as_deref()
          .and_then(|s| {
            if s == "light" {
              Theme::Light.into()
            } else if s == "dark" {
              Theme::Dark.into()
            } else {
              None
            }
          })
          .unwrap_or(Theme::System),
      ),
      system_dark: RwSignal::new(system_prefers_dark()),
    };

    if let Ok(Some(m)) = window().match_media("(prefers-color-scheme: dark)") {
      let on_change = Closure::<dyn Fn()>::new(move || state.system_dark.set(system_prefers_dark()));
      m.set_onchange(Some(on_change.as_ref().unchecked_ref()));
      on_change.forget();
    }

    provide_context(state);

    state
  }

  fn is_dark(&self) -> bool {
    match self.current.get() {
      Theme::Light => false,
      Theme::Dark => true,
      Theme::System => self.system_dark.get(),
    }
  }

  fn set(&self, theme: Theme) {
    self.current.set(theme);
    if let Ok(Some(storage)) = window().local_storage()
      && let Err(e) = storage.set_item(
        THEME_KEY,
        match theme {
          Theme::Light => "light",
          Theme::Dark => "dark",
          Theme::System => "system",
        },
      )
    {
      log::warn!("failed to set theme: {:?}", e)
    }
  }
}

#[component]
fn Layout() -> impl IntoView {
  let theme = expect_context();

  view! {
    <div class="font-sans min-h-screen flex flex-col bg-white text-slate-900 dark:bg-slate-900 dark:text-white transition-colors">
      <header class="flex items-center justify-between h-12 px-4 border-b border-slate-200 dark:border-slate-800">
        <A href=BASE prop:class="font-bold hover:text-emerald-500 transition">
          "Leptos"
        </A>
        <ThemeToggle theme />
      </header>
      <main class="flex-1 flex flex-col items-center justify-center gap-6 p-6">
        <Outlet />
      </main>
    </div>
  }
}

#[component]
fn ThemeToggle(theme: ThemeState) -> impl IntoView {
  let icon = move || {
    if matches!(theme.current.get(), Theme::System) {
      "w-5 h-5 i-hugeicons-computer"
    } else {
      "w-5 h-5 i-hugeicons-sun-03 dark:i-hugeicons-moon-02"
    }
  };

  view! {
    <button
      class="w-9 h-9 rounded-lg flex items-center justify-center hover:bg-slate-100 dark:hover:bg-slate-800 transition cursor-pointer"
      on:click=move |_| theme.set(theme.current.get().cycle())
    >
      <span class=icon />
    </button>
  }
}

#[component]
fn Home() -> impl IntoView {
  let (text, set_text) = signal(String::new());
  let navigate = use_navigate();

  view! {
    <form
      class="flex gap-2"
      on:submit=move |ev| {
        ev.prevent_default();
        let text = text.get().trim().to_owned();
        if !text.is_empty() {
          navigate(
            &format!("/hello/{}", text),
            NavigateOptions {
              resolve: true,
              ..Default::default()
            },
          );
        }
      }
    >
      <input
        type="text"
        placeholder="Type something"
        prop:value=text
        on:input=move |ev| set_text.set(event_target_value(&ev))
        class="px-3 py-2 rounded-lg bg-white border border-slate-300 focus:border-emerald-500 dark:bg-slate-800 dark:border-slate-700 outline-none"
      />
      <button
        type="submit"
        class="px-4 py-2 rounded-lg bg-emerald-500 hover:bg-emerald-600 active:scale-95 transition font-semibold cursor-pointer"
      >
        "Go"
      </button>
    </form>
  }
}

#[derive(Debug, Params, PartialEq)]
struct HelloParams {
  text: String,
}

#[component]
fn Hello() -> impl IntoView {
  let params = use_params::<HelloParams>();
  let text = Memo::new(move |_| params.with(|p| p.as_ref().map_or_else(|_| "???".into(), |p| p.text.clone())));
  let (count, set_count) = signal(0);

  view! {
    <h1 class="text-4xl font-bold text-emerald-600 dark:text-emerald-400">"Hello " {text}</h1>
    <div class="flex items-center gap-4 text-3xl font-bold">
      <button
        class="w-12 h-12 rounded-lg bg-emerald-500 hover:bg-emerald-600 active:scale-95 transition cursor-pointer"
        on:click=move |_| *set_count.write() -= 1
      >
        "−"
      </button>
      <span class="min-w-16 leading-12 text-center tabular-nums">{count}</span>
      <button
        class="w-12 h-12 rounded-lg bg-emerald-500 hover:bg-emerald-600 active:scale-95 transition cursor-pointer"
        on:click=move |_| *set_count.write() += 1
      >
        "+"
      </button>
    </div>
  }
}

#[component]
fn NotFound() -> impl IntoView {
  let path = use_location().pathname;

  view! {
    <div class="flex flex-col items-center gap-4 px-6 text-center">
      <p class="text-8xl font-bold leading-none bg-gradient-to-r from-emerald-500 to-teal-500 dark:from-emerald-400 dark:to-teal-400 bg-clip-text text-transparent">
        "404"
      </p>
      <h1 class="text-2xl font-bold">"Page not found"</h1>
      <p class="text-slate-500 dark:text-slate-400">
        "The path "
        <code class="px-1.5 py-0.5 rounded bg-slate-100 dark:bg-slate-800 text-emerald-700 dark:text-emerald-300">
          {path}
        </code> " doesn't exist."
      </p>
      <A
        href=BASE
        prop:class="inline-block px-4 py-2 rounded-lg bg-emerald-500 hover:bg-emerald-600 active:scale-95 transition font-semibold cursor-pointer"
      >
        "Go home"
      </A>
    </div>
  }
}

#[component]
fn App() -> impl IntoView {
  let theme = ThemeState::init();

  view! {
    <Html
      {..}
      attr:class=move || if theme.is_dark() { "bg-white dark:bg-slate-900 dark" } else { "bg-white dark:bg-slate-900" }
      attr:style=move || if theme.is_dark() { "color-scheme: dark" } else { "color-scheme: light" }
    />
    <Router base=BASE>
      <Routes fallback=|| view! { <NotFound /> }>
        <ParentRoute path=path!("/") view=Layout>
          <Route path=path!("/") view=Home />
          <Route path=path!("/hello/:text") view=Hello />
          <Route path=path!("/*any") view=NotFound />
        </ParentRoute>
      </Routes>
    </Router>
  }
}

#[wasm_bindgen(start)]
pub fn main() -> Result<(), JsError> {
  init_with_level(Level::Debug)?;
  set_once();
  mount_to_body(App);

  Ok(())
}
