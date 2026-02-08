use askama::Template;
use askama_web::WebTemplate;
use axum::extract::State;
use axum::response::{IntoResponse, Response};

use crate::cache::Key;
use crate::handlers::extract::Theme;
use crate::handlers::html::{ErrorResponse, make_error};
use crate::{Database, Page};
use wastebin_core::db::read::{Data, Metadata};
use wastebin_core::expiration::Expiration;

/// Paste view showing the formatted paste.
#[derive(Template, WebTemplate)]
#[template(path = "formatted.html")]
pub(crate) struct Paste {
    page: Page,
    key: Key,
    theme: Option<Theme>,
    can_delete: bool,
    /// If the paste still in the database and can be fetched with another request.
    is_available: bool,
    /// Expiration in case it was set.
    expiration: Option<Expiration>,
    html: String,
    title: Option<String>,
}

/// Paste view showing the formatted paste.
#[derive(Template, WebTemplate)]
#[template(path = "all_list.html")]
pub(crate) struct AllListItems {
    page: Page,
    theme: Option<Theme>,
    is_available: bool,
    html: String,
}

#[expect(clippy::too_many_arguments)]
pub async fn list(
    State(page): State<Page>,
    State(db): State<Database>,
    theme: Option<Theme>,
) -> Result<Response, ErrorResponse> {
    async {
        let data = match db.all_list().await {
            Ok(data) => data,
            Err(err) => {
                println!("return Err(err.into())");
                return Err(err.into());
            }
        };

        let data: Vec<_> = data
            .into_iter()
            .map(|entry| {
                Data {
                    text: entry.title.clone().unwrap_or("".to_string()),
                    metadata: Metadata {
                        uid: Some(entry.id.to_i64()),
                        title: Some(format!("{}", entry.id)),
                        expiration: entry.expiration,
                    },
                }
            })
            .collect();

        let html: String = {
            data.iter()
                .map(|d| {
                    let Data { text, metadata } = d;
                    let title_link = match &metadata.title {
                        Some(l) => format!( "<p><a href=\"/{l}\">{l}<a>"),
                        None => "".to_string(),
                    };
                    let expiration_text = match &metadata.expiration {
                        Some(e) => format!( "<div>Expiration: {e}</div> "),
                        None => "".to_string(),
                    };
                    let html = format!(
                        "<div class=\"list-separator\"> <h3>{text}</h3>{title_link} {expiration_text} </div>"
                    );

                    html
                })
                .collect::<Vec<String>>()
                .join("")
        };
        let paste = AllListItems {
            page: page.clone(),
            theme: theme.clone(),
            is_available: true,
            html,
        };

        Ok(paste.into_response())
    }
    .await
    .map_err(|err| make_error(err, page, theme))
}

#[cfg(test)]
mod tests {
    use crate::test_helpers::{Client, StoreCookies};
    use reqwest::StatusCode;

    #[tokio::test]
    async fn unknown_paste() -> Result<(), Box<dyn std::error::Error>> {
        let client = Client::new(StoreCookies(false)).await;

        let res = client.get("/list/").send().await?;
        assert_eq!(res.status(), StatusCode::OK);

        Ok(())
    }
}
