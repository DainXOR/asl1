use std::sync::Arc;
use axum::Router;
use axum::routing::{get, post};
use crate::service::customer_service::CustomerService;

pub struct CustomerController {
    customer: Arc<CustomerService>,
}

impl CustomerController {
    pub fn new(customer_service: CustomerService) -> Self {
        Self { customer: customer_service.into() }
    }

    pub fn customer_controller(&self, mut router: Router) -> Router {
        let customer_service = self.customer.clone();

        let customer_router = Router::new()
            .route("/", post({
                let customer = customer_service.clone();
                move |dto| async move { customer.create(dto).await }
            }));

        // Puedes agregar más rutas aquí usando el mismo patrón
        // .route("/:id", get({
        //     let customer = customer_service.clone();
        //     move |path| async move { customer.find_by_id(path).await }
        // }))
        // .route("/all", get(|| async { "Get all customers" }));


        router = router.nest("/customers", customer_router);
        return router;
    }
}