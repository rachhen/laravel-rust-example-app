use laravel::auth::{Authenticate, RedirectIfAuthenticated};
use laravel::prelude::*;
use laravel::routing::resource;

use crate::http::handlers::{auth, customers, dashboard, orders, products, settings, welcome, workspaces};

pub fn routes(route: &mut Router) {
    route.get("/", welcome::show);

    route.middleware(RedirectIfAuthenticated).group(|route| {
        route.get("/login", auth::show_login);
        route.post("/login", auth::login);
        route.get("/register", auth::show_register);
        route.post("/register", auth::register);
    });

    route.middleware(Authenticate).group(|route| {
        route.post("/logout", auth::logout);
        route.get("/dashboard", dashboard::show);

        route.post("/workspaces", workspaces::store);
        route.put("/workspace", workspaces::switch);

        route.get("/settings", settings::show);
        route.put("/settings/organization", settings::organization::update);
        route.post("/settings/plan", settings::plan::store);
        route.post("/settings/members", settings::members::store);
        route.delete("/settings/members/{user}", settings::members::destroy);

        resource!(customers);
        resource!(customers::addresses);
        resource!(products);
        resource!(orders);
        resource!(orders::order_items);
        resource!(orders::shipments);
    });

    route.fallback(async || laravel::abort(404));
}
