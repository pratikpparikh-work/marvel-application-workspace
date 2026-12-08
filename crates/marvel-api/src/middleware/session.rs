use salvo::prelude::*;

pub struct SessionMiddleware;

impl SessionMiddleware {
    pub fn new() -> Self {
        Self
    }
}

impl Default for SessionMiddleware {
    fn default() -> Self {
        Self::new()
    }
}

#[handler]
impl SessionMiddleware {
    async fn handle(
        &self,
        req: &mut Request,
        depot: &mut Depot,
        res: &mut Response,
        ctrl: &mut FlowCtrl,
    ) {
        ctrl.call_next(req, depot, res).await;
    }
}
