use std::sync::Arc;

use salvo::prelude::*;

use crate::state::AppState;

pub struct StateHandler {
    state: Arc<AppState>,
}

impl StateHandler {
    pub fn new(state: Arc<AppState>) -> Self {
        Self { state }
    }
}

#[handler]
impl StateHandler {
    async fn handle(
        &self,
        req: &mut Request,
        depot: &mut Depot,
        res: &mut Response,
        ctrl: &mut FlowCtrl,
    ) {
        depot.insert_typed(self.state.clone());
        ctrl.call_next(req, depot, res).await;
    }
}
