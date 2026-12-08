use dioxus::prelude::*;

use crate::api::types::{Paginated, RosterResponse};
use crate::hooks::use_api_client;

#[allow(clippy::type_complexity)]
pub fn use_rosters() -> (
    Signal<Vec<RosterResponse>>,
    Signal<bool>,
    Signal<Option<String>>,
    Box<dyn FnMut() + 'static>,
) {
    let mut rosters = use_signal(Vec::<RosterResponse>::new);
    let mut loading = use_signal(|| true);
    let mut error = use_signal(|| None);

    let api_client = match use_api_client() {
        Some(client) => client,
        None => {
            return (rosters, loading, error, Box::new(|| {}));
        }
    };

    let client = api_client.read().clone();

    {
        let c = client.clone();
        use_effect(move || {
            loading.set(true);
            let c = c.clone();
            spawn(async move {
                match c.list_rosters(1, 20).await {
                    Ok(result) => rosters.set(result.data),
                    Err(e) => error.set(Some(e)),
                }
                loading.set(false);
            });
        });
    }

    let refresh: Box<dyn FnMut() + 'static> = {
        Box::new(move || {
            loading.set(true);
            let c = client.clone();
            spawn(async move {
                match c.list_rosters(1, 20).await {
                    Ok(result) => rosters.set(result.data),
                    Err(e) => error.set(Some(e)),
                }
                loading.set(false);
            });
        })
    };

    (rosters, loading, error, refresh)
}

#[allow(clippy::type_complexity)]
pub fn use_rosters_paginated(
    page: Signal<usize>,
    limit: usize,
) -> (
    Signal<Vec<RosterResponse>>,
    Signal<bool>,
    Signal<Option<String>>,
    Signal<Option<Paginated<RosterResponse>>>,
    Box<dyn FnMut() + 'static>,
) {
    let mut rosters = use_signal(Vec::<RosterResponse>::new);
    let mut loading = use_signal(|| true);
    let mut error = use_signal(|| None);
    let mut paginated = use_signal(|| None);

    let client = use_api_client().as_ref().map(|s| s.read().clone());

    let resource = use_resource(move || {
        let client = client.clone();
        let page = page;
        let limit = limit;
        async move {
            let p = *page.read();
            if let Some(c) = client {
                c.list_rosters(p as u64, limit as u64).await
            } else {
                Ok(Paginated {
                    data: vec![],
                    page: p as u64,
                    limit: limit as u64,
                    total: 0,
                })
            }
        }
    });

    use_effect(move || {
        let state = *resource.state().read();
        let value_signal = resource.value();
        let value = value_signal.read();

        if state == UseResourceState::Ready {
            loading.set(false);
            match &*value {
                Some(Ok(result)) => {
                    rosters.set(result.data.clone());
                    paginated.set(Some(result.clone()));
                }
                Some(Err(e)) => {
                    error.set(Some(e.clone()));
                }
                None => {}
            }
        } else {
            loading.set(true);
        }
    });

    let mut resource = resource;
    let refresh: Box<dyn FnMut() + 'static> = Box::new(move || {
        resource.restart();
    });

    (rosters, loading, error, paginated, refresh)
}
