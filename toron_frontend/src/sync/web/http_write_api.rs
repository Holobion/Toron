use crate::{
    models::AccessToken,
    services::current_origin,
    sync::{UploadMethod, UploadRequest, WriteApi},
};

/// The backend write API, called with `fetch` on the origin that serves the page.
#[derive(Clone, Debug)]
pub struct HttpWriteApi {
    http: reqwest::Client,
    origin: String,
}

impl HttpWriteApi {
    /// Builds a client for the backend served on the same origin as the page.
    pub fn for_current_origin() -> Self {
        Self {
            http: reqwest::Client::new(),
            origin: current_origin(),
        }
    }
}

impl WriteApi for HttpWriteApi {
    async fn send(&self, request: &UploadRequest, token: &AccessToken) -> u16 {
        let url = format!("{}{}", self.origin, request.path);
        let builder = match request.method {
            UploadMethod::Put => self.http.put(url),
            UploadMethod::Patch => self.http.patch(url),
            UploadMethod::Delete => self.http.delete(url),
        }
        .header("authorization", token.authorization_header());
        let builder = match &request.body {
            Some(body) => builder.json(body),
            None => builder,
        };
        builder
            .send()
            .await
            .map_or(0, |response| response.status().as_u16())
    }
}
