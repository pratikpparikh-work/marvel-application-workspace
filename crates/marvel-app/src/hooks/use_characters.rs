use dioxus::prelude::*;

use crate::api::types::{CharacterSummary, Paginated};
use crate::hooks::use_api_client;

#[allow(clippy::type_complexity)]
pub fn use_characters() -> (
    Signal<Vec<CharacterSummary>>,
    Signal<bool>,
    Signal<Option<String>>,
    Box<dyn FnMut() + 'static>,
) {
    let mut characters = use_signal(Vec::<CharacterSummary>::new);
    let mut loading = use_signal(|| true);
    let mut error = use_signal(|| None);

    let api_client = match use_api_client() {
        Some(client) => client,
        None => {
            return (characters, loading, error, Box::new(|| {}));
        }
    };

    let client = api_client.read().clone();

    {
        let c = client.clone();
        use_effect(move || {
            loading.set(true);
            let c = c.clone();
            spawn(async move {
                match c.list_characters(1, 20).await {
                    Ok(result) => {
                        let summaries: Vec<CharacterSummary> = result
                            .data
                            .into_iter()
                            .map(CharacterSummary::from)
                            .collect();
                        characters.set(summaries);
                    }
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
                match c.list_characters(1, 20).await {
                    Ok(result) => {
                        let summaries: Vec<CharacterSummary> = result
                            .data
                            .into_iter()
                            .map(CharacterSummary::from)
                            .collect();
                        characters.set(summaries);
                    }
                    Err(e) => error.set(Some(e)),
                }
                loading.set(false);
            });
        })
    };

    (characters, loading, error, refresh)
}

#[allow(clippy::type_complexity)]
pub fn use_characters_paginated(
    page: Signal<usize>,
    limit: usize,
) -> (
    Signal<Vec<CharacterSummary>>,
    Signal<bool>,
    Signal<Option<String>>,
    Signal<Option<Paginated<CharacterSummary>>>,
    Box<dyn FnMut() + 'static>,
) {
    let mut characters = use_signal(Vec::<CharacterSummary>::new);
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
                c.list_characters(p as u64, limit as u64).await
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
                    let mapped = result.clone().map(CharacterSummary::from);
                    characters.set(mapped.data.clone());
                    paginated.set(Some(mapped));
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

    (characters, loading, error, paginated, refresh)
}
