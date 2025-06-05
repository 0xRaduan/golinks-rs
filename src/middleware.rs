use crate::auth::{check_ip_allowlist, forbidden_response};
use actix_web::{
    body::EitherBody,
    dev::{forward_ready, Service, ServiceRequest, ServiceResponse, Transform},
    Error,
};
use futures_util::future::LocalBoxFuture;
use ipnetwork::IpNetwork;
use std::future::{ready, Ready};
use std::rc::Rc;

/// Middleware for IP allowlist checking
pub struct IpAllowlistMiddleware {
    allowlist: Rc<Vec<IpNetwork>>,
}

impl IpAllowlistMiddleware {
    pub fn new(allowlist: Vec<IpNetwork>) -> Self {
        Self {
            allowlist: Rc::new(allowlist),
        }
    }
}

impl<S, B> Transform<S, ServiceRequest> for IpAllowlistMiddleware
where
    S: Service<ServiceRequest, Response = ServiceResponse<B>, Error = Error>,
    S::Future: 'static,
    B: 'static,
{
    type Response = ServiceResponse<EitherBody<B>>;
    type Error = Error;
    type Transform = IpAllowlistMiddlewareService<S>;
    type InitError = ();
    type Future = Ready<Result<Self::Transform, Self::InitError>>;

    fn new_transform(&self, service: S) -> Self::Future {
        ready(Ok(IpAllowlistMiddlewareService {
            service,
            allowlist: self.allowlist.clone(),
        }))
    }
}

pub struct IpAllowlistMiddlewareService<S> {
    service: S,
    allowlist: Rc<Vec<IpNetwork>>,
}

impl<S, B> Service<ServiceRequest> for IpAllowlistMiddlewareService<S>
where
    S: Service<ServiceRequest, Response = ServiceResponse<B>, Error = Error>,
    S::Future: 'static,
    B: 'static,
{
    type Response = ServiceResponse<EitherBody<B>>;
    type Error = Error;
    type Future = LocalBoxFuture<'static, Result<Self::Response, Self::Error>>;

    forward_ready!(service);

    fn call(&self, req: ServiceRequest) -> Self::Future {
        // Skip IP check for health endpoint
        if req.path() == "/_/health" {
            let fut = self.service.call(req);
            return Box::pin(async move { 
                let res = fut.await?;
                Ok(res.map_into_left_body())
            });
        }

        // Check IP allowlist
        if !check_ip_allowlist(&req, &self.allowlist) {
            log::warn!(
                "Access denied for IP: {:?} on path: {}",
                req.peer_addr(),
                req.path()
            );
            return Box::pin(async move {
                Ok(req.into_response(forbidden_response().map_into_right_body()))
            });
        }

        let fut = self.service.call(req);
        Box::pin(async move { 
            let res = fut.await?;
            Ok(res.map_into_left_body())
        })
    }
}