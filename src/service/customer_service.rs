use axum::extract::Path;
use axum::http::StatusCode;
use axum::Json;
use crate::dto::customer_dto::CustomerDTO;
use crate::entity::customer;
use crate::repository::customer_repository::CustomerRepository;
use sea_orm::DbErr;

pub struct CustomerService {
    customer_repo: CustomerRepository,
}

impl CustomerService {
    pub fn new(customer_repo: CustomerRepository) -> Self {
        Self { customer_repo }
    }

    pub async fn create(&self, Json(customer): Json<CustomerDTO>) -> (StatusCode, Json<Result<CustomerDTO, DbErr>>) {
        let mut entity: customer::Model = customer.into();
        entity.id = 0;
        entity.account_number = String::new();
        entity.balance = 0.0;

        let result = self.customer_repo.create(entity).await;

        match result {
            Ok(c) => (StatusCode::CREATED, Json(Ok(c.into()))),
            Err(e) => (StatusCode::INTERNAL_SERVER_ERROR, Json(Err(e))),
        }
    }

    pub async fn find_by_id(&self, Path(id): Path<u32>) -> (StatusCode, Option<CustomerDTO>) {
        let customer = self.customer_repo.find_by_id(id).await;

        match customer {
            Some(c) => (StatusCode::OK, Some(c.into())),
            None => (StatusCode::NOT_FOUND, None),
        }
    }

    pub async fn find_by_account_number(&self, Path(account_number): Path<&str>) -> (StatusCode, Option<CustomerDTO>) {
        let customer = self.customer_repo.find_by_account_number(account_number).await;
        
        match customer {
            Some(c) => (StatusCode::OK, Some(c.into())),
            None => (StatusCode::NOT_FOUND, None),
        }
    }
}