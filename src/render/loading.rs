//! The placeholder shown while a repository is being opened.

use yew::prelude::*;

use super::loading_dots;

/// The view inputs for [`LoadingView`]. `clone_url` is `None` on the repository
/// index, where there is no repository to clone.
#[derive(Properties, PartialEq, Clone)]
pub(crate) struct LoadingProps {
    pub clone_url: Option<String>,
}

#[function_component(LoadingView)]
pub(crate) fn loading_view_component(props: &LoadingProps) -> Html {
    loading_view(props)
}

pub(crate) fn loading_view(props: &LoadingProps) -> Html {
    let LoadingProps { clone_url } = props;

    html! {
        <>
            <p class="msg">
                if clone_url.is_some() {
                    { "Loading repository " }
                } else {
                    { "Loading " }
                }
                { loading_dots() }
            </p>
            if let Some(url) = clone_url {
                <h3 class="summary-heading">{ "Clone" }</h3>
                <p class="msg">
                    { "Large repositories may take a while to open. To fetch it locally:" }
                </p>
                <div class="clone-url">{ format!("git clone {url}") }</div>
            }
        </>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Render `LoadingView` to a static HTML string via SSR, breaking adjacent
    /// tags onto their own lines. See `render::tag` for why we go through SSR.
    fn render(props: LoadingProps) -> String {
        let html = futures::executor::block_on(
            yew::ServerRenderer::<LoadingView>::with_props(move || props)
                .hydratable(false)
                .render(),
        );
        html.replace("><", ">\n<")
    }

    #[test]
    fn test_loading_html_with_clone_url() {
        insta::assert_snapshot!(render(LoadingProps {
            clone_url: Some("https://example.org/repo.git".to_string()),
        }));
    }

    #[test]
    fn test_loading_html_index() {
        insta::assert_snapshot!(render(LoadingProps { clone_url: None }));
    }
}
