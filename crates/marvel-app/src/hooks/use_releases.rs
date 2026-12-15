use std::collections::HashMap;

use chrono::NaiveDate;
use dioxus::prelude::*;

use crate::api::types::{ReleaseList, ReleaseSummary};
use crate::api::ApiClient;
use crate::hooks::use_api_client;

const CACHE_LIMIT: usize = 48;

static LIST_CACHE: GlobalSignal<HashMap<ReleaseKey, ReleaseList>> = Signal::global(HashMap::new);
static SUMMARY_CACHE: GlobalSignal<HashMap<ReleaseKey, ReleaseSummary>> =
    Signal::global(HashMap::new);

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ReleaseKey {
    pub start: NaiveDate,
    pub end: NaiveDate,
    pub kind: String,
    pub variants: bool,
    pub character: Option<String>,
}

pub struct ReleaseState<T: 'static> {
    pub data: Signal<Option<(ReleaseKey, T)>>,
    pub loading: Signal<bool>,
    pub error: Signal<Option<String>>,
    pub retry: Signal<u32>,
}

impl<T> Clone for ReleaseState<T> {
    fn clone(&self) -> Self {
        *self
    }
}
impl<T> Copy for ReleaseState<T> {}

async fn fetch_list(client: &ApiClient, key: &ReleaseKey) -> Result<ReleaseList, String> {
    client
        .list_releases(
            key.start,
            key.end,
            &key.kind,
            key.variants,
            key.character.as_deref(),
        )
        .await
}

async fn fetch_summary(client: &ApiClient, key: &ReleaseKey) -> Result<ReleaseSummary, String> {
    client
        .release_summary(
            key.start,
            key.end,
            &key.kind,
            key.variants,
            key.character.as_deref(),
        )
        .await
}

fn remember<T: Clone + 'static>(
    cache: &GlobalSignal<HashMap<ReleaseKey, T>>,
    key: ReleaseKey,
    value: T,
) {
    let mut cache = cache.write();
    if cache.len() >= CACHE_LIMIT {
        cache.clear();
    }
    cache.insert(key, value);
}

pub fn invalidate_release_cache() {
    LIST_CACHE.write().clear();
    SUMMARY_CACHE.write().clear();
}

pub fn use_releases(key: ReleaseKey, next: Option<ReleaseKey>) -> ReleaseState<ReleaseList> {
    let client = use_api_client().map(|c| c.read().clone());
    let mut data = use_signal(|| None::<(ReleaseKey, ReleaseList)>);
    let mut loading = use_signal(|| true);
    let mut error = use_signal(|| None::<String>);
    let retry = use_signal(|| 0u32);

    let _resource = use_resource(use_reactive(
        (&key, &next),
        move |(key, next): (ReleaseKey, Option<ReleaseKey>)| {
            let client = client.clone();
            let _ = retry();
            async move {
                let Some(client) = client else {
                    loading.set(false);
                    return;
                };
                let cached = LIST_CACHE.peek().get(&key).cloned();
                match cached {
                    Some(hit) => {
                        data.set(Some((key.clone(), hit)));
                        loading.set(false);
                    }
                    None => loading.set(true),
                }
                match fetch_list(&client, &key).await {
                    Ok(list) => {
                        remember(&LIST_CACHE, key.clone(), list.clone());
                        data.set(Some((key, list)));
                        error.set(None);
                    }
                    Err(e) => error.set(Some(e)),
                }
                loading.set(false);
                if let Some(next) = next {
                    if !LIST_CACHE.peek().contains_key(&next) {
                        if let Ok(list) = fetch_list(&client, &next).await {
                            remember(&LIST_CACHE, next, list);
                        }
                    }
                }
            }
        },
    ));

    ReleaseState {
        data,
        loading,
        error,
        retry,
    }
}

pub fn use_release_summary(key: ReleaseKey) -> ReleaseState<ReleaseSummary> {
    let client = use_api_client().map(|c| c.read().clone());
    let mut data = use_signal(|| None::<(ReleaseKey, ReleaseSummary)>);
    let mut loading = use_signal(|| true);
    let mut error = use_signal(|| None::<String>);
    let retry = use_signal(|| 0u32);

    let _resource = use_resource(use_reactive((&key,), move |(key,): (ReleaseKey,)| {
        let client = client.clone();
        let _ = retry();
        async move {
            let Some(client) = client else {
                loading.set(false);
                return;
            };
            let cached = SUMMARY_CACHE.peek().get(&key).cloned();
            match cached {
                Some(hit) => {
                    data.set(Some((key.clone(), hit)));
                    loading.set(false);
                }
                None => loading.set(true),
            }
            match fetch_summary(&client, &key).await {
                Ok(summary) => {
                    remember(&SUMMARY_CACHE, key.clone(), summary.clone());
                    data.set(Some((key, summary)));
                    error.set(None);
                }
                Err(e) => error.set(Some(e)),
            }
            loading.set(false);
        }
    }));

    ReleaseState {
        data,
        loading,
        error,
        retry,
    }
}
