use std::time::Duration;

use leptos::{logging, prelude::*};
use leptos_router::{
    NavigateOptions,
    components::{A, Outlet, ParentRoute, Redirect, Route, Router, Routes},
    hooks::{use_navigate, use_params_map},
    path,
};
use reactive_stores::Store;

fn main() {
    mount_to_body(App);
}

#[component]
pub fn App() -> impl IntoView {
    provide_context(Store::new(GlobalState::default()));
    view! {
        <Router>
            <h1>"Hello"</h1>
            <Routes fallback={NotFound}>
                <Route path=path!("") view={move || view!{ <Redirect path="/parent/1/foo" />}} />
                <ParentRoute path=path!("parent/:id") view=Parent>
                    <Route path=path!("") view=move || () />
                    <Route path=path!("foo") view=Foo />
                    <Route path=path!("bar") view=Bar />
                </ParentRoute>
            </Routes>
        </Router>
    }
}

#[derive(Clone)]
pub struct Data(u32);

#[derive(Default, Store)]
pub struct GlobalState {
    id: u32,
}

#[component]
pub fn Parent() -> impl IntoView {
    logging::log!("Rendering Parent");
    Owner::on_cleanup(move || logging::log!("Cleaning-up Parent"));
    let params = use_params_map();
    let res = LocalResource::new(move || async move {
        logging::log!("Fetching data...");
        gloo_timers::future::sleep(Duration::from_secs(2)).await;
        let id = params.read().get("id").unwrap_or_default().parse().unwrap();
        logging::log!("Done fetching data");
        Data(id)
    });

    let state = expect_context::<Store<GlobalState>>();
    view! {
        <h2>"Foo"</h2>
        <ul>
            <li><A href="foo">"foo"</A></li>
            <li><A href="bar">"bar"</A></li>
        </ul>
        <Suspense fallback={move || view!{ <p>"Loading..."</p>}}>
        { move || Suspend::new(async move {
            let data = res.await;
            state.id().set(data.0);
            view! {
                <p>"Data is "{data.0}</p>
                <Outlet />
            }
        })}
        </Suspense>
    }
}

#[component]
pub fn Foo() -> impl IntoView {
    logging::log!("Rendering Foo");
    Owner::on_cleanup(move || logging::log!("Cleaning-up Foo"));
    let state = expect_context::<Store<GlobalState>>();
    let navigate = use_navigate();
    let on_click = move |_| {
        let new_url = format!("/parent/{}/foo", state.id().get() + 1);
        navigate(&new_url, NavigateOptions::default());
    };
    // This one causes a runtime exception for some reason...
    let id = Signal::derive(move || state.id().get());
    // This one works
    // let id = move || state.id().get();
    view! {
        <h4>"Foo"</h4>
        <p>"Id in global state is "{id}</p>
        <button on:click={on_click}>"click"</button>
    }
}

#[component]
pub fn Bar() -> impl IntoView {
    logging::log!("Rendering Bar");
    Owner::on_cleanup(move || logging::log!("Cleaning-up Bar"));
    view! {
        <h4>"Bar"</h4>
    }
}

#[component]
pub fn NotFound() -> impl IntoView {
    view! {
        <p>"Not found!"</p>
    }
}
