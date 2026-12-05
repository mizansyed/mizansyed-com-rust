use laravel::prelude::*;
use laravel::view::View;

pub async fn show() -> View {
    view(
        "home",
        data! {
            github => "https://github.com/mizansyed",
            linkedin => "https://www.linkedin.com/in/mizansyed",
            twitter => "https://twitter.com/mizansyed",
            bluesky => "https://bsky.app/profile/mizansyed.bsky.social",
            dev_null => "https://dev-null.sh/@mizansyed",
        },
    )
}
