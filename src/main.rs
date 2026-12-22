#![allow(unreachable_code)]

mod api;
mod components;
mod data;
mod faq_content;
mod pages;
mod pricing;
mod push_notifications;
mod rv_media_previews;
mod timezone;

use components::{saved_cookie_consent, CookieConsentBanner, CookieConsentContext, Footer, Header};
use pages::*;

use dioxus::prelude::*;

const MAIN_CSS: Asset = asset!(
    "/assets/main.css",
    AssetOptions::css().with_static_head(true)
);
// Route styles must be available before client-side navigation. Loading these
// only from inside each page causes a visible unstyled frame on the first visit
// to that route; subsequent visits merely hide the issue behind the cache.
const ABOUT_CSS: Asset = asset!(
    "/assets/css/about.css",
    AssetOptions::css().with_static_head(true)
);
const PARKS_CSS: Asset = asset!(
    "/assets/css/parks.css",
    AssetOptions::css().with_static_head(true)
);
const CHECKOUT_CSS: Asset = asset!(
    "/assets/css/checkout.css",
    AssetOptions::css().with_static_head(true)
);
const CONFIRMED_CSS: Asset = asset!(
    "/assets/css/confirmed.css",
    AssetOptions::css().with_static_head(true)
);
const CONTACT_CSS: Asset = asset!(
    "/assets/css/contact.css",
    AssetOptions::css().with_static_head(true)
);
const DELIVERY_CSS: Asset = asset!(
    "/assets/css/delivery.css",
    AssetOptions::css().with_static_head(true)
);
const RV_DETAIL_CSS: Asset = asset!(
    "/assets/css/rv_detail.css",
    AssetOptions::css().with_static_head(true)
);
const RV_SALES_CSS: Asset = asset!(
    "/assets/css/rv_sales.css",
    AssetOptions::css().with_static_head(true)
);
const TERMS_CSS: Asset = asset!(
    "/assets/css/terms.css",
    AssetOptions::css().with_static_head(true)
);
const FAQ_CSS: Asset = asset!(
    "/assets/css/faq.css",
    AssetOptions::css().with_static_head(true)
);
const PARALLAX_JS: Asset = asset!("/assets/parallax.js");

fn main() {
    api::capture_google_auth_callback();
    dioxus::launch(App);
}

#[allow(unreachable_code)]
#[derive(Clone, Routable, PartialEq)]
#[rustfmt::skip]
pub enum Route {
    #[layout(SiteShell)]
        #[route("/")]
        Home {},
        #[route("/catalog")]
        Catalog {},
        #[route("/rv/:slug/")]
        RvDetail { slug: String },
        #[route("/checkout")]
        Checkout {},
        #[route("/confirmed")]
        Confirmed {},
        #[route("/contact/")]
        Contact {},
        #[route("/about/")]
        About {},
        #[redirect("/aboutus", || Route::About {})]
        #[route("/parks-in-our-range/")]
        ParksInOurRange {},
        #[route("/parks/:slug/")]
        ParkDetail { slug: String },
        #[redirect("/attractions", || Route::ParksInOurRange {})]
        #[redirect("/restaurants", || Route::ParksInOurRange {})]
        #[redirect("/cooler-trailers", || Route::ParksInOurRange {})]
        #[route("/delivery/")]
        Delivery {},
        #[route("/rv-sales/")]
        RvSales {},
        #[route("/rv-sales/:sale_id/")]
        RvSaleDetail { sale_id: String },
        #[route("/rv-sales/listing/?:sale_id")]
        LegacyRvSaleDetail { sale_id: String },
        #[route("/terms/")]
        Terms {},
        #[route("/faq/")]
        Faq {},
        #[redirect("/trailertnc", || Route::Terms {})]
        #[route("/privacy/")]
        Privacy {},
        #[route("/login")]
        Login {},
        #[route("/register")]
        Register {},
        #[route("/auth/callback")]
        AuthCallback {},
        #[route("/account")]
        Account {},
        #[route("/admin")]
        Admin {},
}

#[derive(Clone, Copy)]
pub struct BookingLaunchRequest(pub Signal<bool>);

#[derive(Clone, Copy)]
pub struct AuthSession(pub Signal<Option<api::AuthUser>>);

#[derive(Clone, Copy)]
pub struct SaleSeoContext(pub Signal<Option<(String, api::sales::Listing)>>);

pub fn booking_launch_requires_home(route: &Route) -> bool {
    !matches!(route, Route::Home {})
}

const SITE_URL: &str = match option_env!("VL_FRONTEND_BASE_URL") {
    Some(value) => value,
    None => "https://vlrental.github.io/viktor_rv_front",
};

fn canonical_url(path: &str) -> String {
    if path == "/" {
        format!("{SITE_URL}/")
    } else {
        format!("{SITE_URL}{}/", path.trim_end_matches('/'))
    }
}

#[derive(Clone, PartialEq)]
struct SeoMetadata {
    title: String,
    description: String,
    canonical: String,
    robots: &'static str,
    image: String,
}

impl SeoMetadata {
    fn indexed(title: impl Into<String>, description: impl Into<String>, path: &str) -> Self {
        Self {
            title: title.into(),
            description: description.into(),
            canonical: canonical_url(path),
            robots: "index,follow,max-image-preview:large,max-snippet:-1,max-video-preview:-1",
            image: format!("{SITE_URL}/og-image.webp"),
        }
    }

    fn private(title: impl Into<String>, description: impl Into<String>, path: &str) -> Self {
        Self {
            title: title.into(),
            description: description.into(),
            canonical: canonical_url(path),
            robots: "noindex,nofollow",
            image: format!("{SITE_URL}/og-image.webp"),
        }
    }
}

fn seo_metadata(route: &Route) -> SeoMetadata {
    match route {
        Route::Home {} => SeoMetadata::indexed(
            "RV Rental Kelowna — Delivered & Set Up | VL Rental",
            "Find your RV or camper rental in Kelowna. Compare guest ratings and reviews, with delivery and setup at approved destinations within 150 km.",
            "/",
        ),
        Route::Catalog {} => {
            let mut metadata = SeoMetadata::indexed(
                "RV Rentals in Kelowna & Okanagan | VL Rental",
                "Browse VL Rental travel trailers and fifth wheels available for delivery throughout the Okanagan.",
                "/",
            );
            metadata.robots = "noindex,follow";
            metadata
        }
        Route::RvDetail { slug } => data::rv_listings()
            .into_iter()
            .find(|listing| listing.slug == data::canonical_rv_slug(slug))
            .map(|listing| {
                let description = match listing.slug {
                    "jayco26" => "Rent the Jayco 26 ft model from VL Rental with delivery and setup in Kelowna and approved Okanagan destinations. Its full bumper-to-bumper length is 30 ft.",
                    "2015-keystone-bullet" => "Rent the Keystone Bullet 272BHS from VL Rental. It sleeps up to eight and has a full 30 ft bumper-to-bumper length, with delivery and setup in approved Okanagan destinations.",
                    "2014-forest-river-rockwood" => "Rent the Forest River Rockwood 18 ft model from VL Rental with delivery and setup in Kelowna and approved Okanagan destinations. Its full bumper-to-bumper length is 21 ft.",
                    "2025-open-range-1" | "2025-highland-ridge-2" => "Rent this Open Range 26BHS from VL Rental. It sleeps up to eight and has a full 30 ft bumper-to-bumper length, with delivery and setup in approved Okanagan destinations.",
                    "2017-keystone-outback-ultra" => "Rent the Keystone Outback Ultra-Lite from VL Rental. It sleeps up to six and has a full 31 ft bumper-to-bumper length, with delivery and setup in approved Okanagan destinations.",
                    _ => return SeoMetadata::indexed(
                        format!("{} Rental in Kelowna | VL Rental", listing.title),
                        format!(
                            "Rent the {} from VL Rental with delivery and setup available in Kelowna and approved Okanagan destinations. View details and request your dates.",
                            listing.title
                        ),
                        &format!("/rv/{}", listing.slug),
                    ),
                };
                SeoMetadata::indexed(
                    format!("{} Rental in Kelowna | VL Rental", listing.title),
                    description,
                    &format!("/rv/{}", listing.slug),
                )
            })
            .unwrap_or_else(|| {
                SeoMetadata::indexed(
                    "RV Rental in Kelowna | VL Rental",
                    "View this VL Rental RV with delivery and setup available in Kelowna and approved Okanagan destinations.",
                    &format!("/rv/{slug}"),
                )
            }),
        Route::Contact {} => SeoMetadata::indexed(
            "Contact VL Rental | Kelowna RV Rentals",
            "Contact VL Rental for RV availability, delivery questions, and booking help in Kelowna and the Okanagan.",
            "/contact",
        ),
        Route::About {} => SeoMetadata::indexed(
            "About VL Rental | Okanagan RV Rentals",
            "Learn about VL Rental, a Kelowna-based RV rental service offering delivered and set-up travel trailers across approved Okanagan destinations.",
            "/about",
        ),
        Route::ParksInOurRange {} => SeoMetadata::indexed(
            "Parks in Our Range | Okanagan RV Campgrounds | VL Rental",
            "Explore Okanagan and Shuswap campgrounds. RV delivery depends on the actual road route, our 150 km limit and campsite approval.",
            "/parks-in-our-range",
        ),
        Route::ParkDetail { slug } => match slug.as_str() {
            "bear-creek" => SeoMetadata::indexed(
                "RV Delivery to Bear Creek Provincial Park | VL Rental",
                "Plan RV delivery to a reserved Bear Creek Provincial Park campsite, subject to site, trailer-fit and Westside Road access approval.",
                "/parks/bear-creek",
            ),
            "fintry" => SeoMetadata::indexed(
                "RV Delivery to Fintry Provincial Park | VL Rental",
                "Rent an RV for Fintry Provincial Park in the Okanagan. VL Rental delivers, levels and sets up your trailer at your reserved campsite.",
                "/parks/fintry",
            ),
            "ellison" => SeoMetadata::indexed(
                "RV Delivery to Ellison Provincial Park | VL Rental",
                "Rent an RV for Ellison Provincial Park near Vernon. VL Rental delivers, levels and sets up your trailer at your reserved campsite.",
                "/parks/ellison",
            ),
            "kekuli-bay" => SeoMetadata::indexed(
                "RV Delivery to Kekuli Bay Provincial Park | VL Rental",
                "Rent a delivered RV for Kekuli Bay Provincial Park near Vernon, with setup at your reserved Kalamalka Lake campsite.",
                "/parks/kekuli-bay",
            ),
            "okanagan-lake" => SeoMetadata::indexed(
                "RV Delivery to Okanagan Lake Provincial Park | VL Rental",
                "Plan RV delivery to an approved North or South campground site at Okanagan Lake Provincial Park, 11 km north of Summerland.",
                "/parks/okanagan-lake",
            ),
            "okanagan-falls" => SeoMetadata::indexed(
                "RV Delivery to sx̌ʷəx̌ʷnitkʷ Park | VL Rental",
                "Plan a delivered RV stay at sx̌ʷəx̌ʷnitkʷ Park in Okanagan Falls, with setup at your reserved riverside campsite.",
                "/parks/okanagan-falls",
            ),
            "vaseux-lake" => SeoMetadata::indexed(
                "RV Delivery to Vaseux Lake Provincial Park | VL Rental",
                "Rent a delivered RV for Vaseux Lake Provincial Park between Okanagan Falls and Oliver, subject to campsite and route approval.",
                "/parks/vaseux-lake",
            ),
            "swiws" => SeoMetadata::indexed(
                "RV Delivery to sẁiẁs Park in Osoyoos | VL Rental",
                "Request RV delivery and setup at sẁiẁs Provincial Park on Osoyoos Lake, subject to the 150 km road-distance limit.",
                "/parks/swiws",
            ),
            "shuswap-lake" => SeoMetadata::indexed(
                "RV Delivery to Shuswap Lake Provincial Park | VL Rental",
                "Explore RV camping at Shuswap Lake Provincial Park in Scotch Creek. Delivery requires a road-distance and campsite check before booking.",
                "/parks/shuswap-lake",
            ),
            "herald" => SeoMetadata::indexed(
                "RV Delivery to Herald Provincial Park | VL Rental",
                "Plan an RV stay at Herald Provincial Park near Tappen with delivery and setup, subject to route and campsite approval.",
                "/parks/herald",
            ),
            _ => SeoMetadata::private(
                "Park Delivery Guide | VL Rental",
                "VL Rental park delivery guide.",
                &format!("/parks/{slug}"),
            ),
        },
        Route::Delivery {} => SeoMetadata::indexed(
            "RV Rental Delivery & Setup in Kelowna and Okanagan | VL Rental",
            "RV delivery and setup within 150 km of Kelowna. CA$150 through 40 km, then CA$2.50 per additional kilometre each way.",
            "/delivery",
        ),
        Route::RvSales {} => SeoMetadata::indexed(
            "RVs for Sale in Kelowna | VL Rental",
            "Browse RVs for sale in Kelowna, British Columbia. View asking prices, vehicle details and photos, and contact VL Rental to arrange a viewing.",
            "/rv-sales",
        ),
        Route::RvSaleDetail { sale_id } => {
            let mut metadata = SeoMetadata::private(
                "RV Sale Listing | VL Rental",
                "View this RV's photos, asking price and description, and arrange a viewing with VL Rental.",
                "/rv-sales/listing",
            );
            metadata.canonical = format!("{SITE_URL}{}", Route::RvSaleDetail { sale_id: sale_id.clone() });
            metadata
        }
        Route::LegacyRvSaleDetail { sale_id } => SeoMetadata::private(
            "RV Sale Listing Moved | VL Rental",
            "Continue to the current RV sale listing.",
            &format!("/rv-sales/{sale_id}"),
        ),
        Route::Terms {} => SeoMetadata::indexed(
            "Rental Terms | VL Rental",
            "Read VL Rental RV terms for mandatory trip charges, payments, delivery, cancellations and customer responsibilities.",
            "/terms",
        ),
        Route::Faq {} => SeoMetadata::indexed(
            "RV Rental FAQ | Kelowna Delivery, Booking & Setup | VL Rental",
            "Answers about VL Rental RV delivery, campsite setup, booking, payments, paid extras and dry camping in Kelowna and the Okanagan.",
            "/faq",
        ),
        Route::Privacy {} => SeoMetadata::indexed(
            "Privacy & Cookie Policy | VL Rental",
            "Learn how VL Rental handles personal information, browser storage, cookies, service providers, and privacy choices in Canada.",
            "/privacy",
        ),
        Route::Checkout {} => SeoMetadata::private(
            "Checkout | VL Rental",
            "Complete your VL Rental booking.",
            "/checkout",
        ),
        Route::Confirmed {} => SeoMetadata::private(
            "Booking Confirmation | VL Rental",
            "VL Rental booking confirmation.",
            "/confirmed",
        ),
        Route::Login {} => SeoMetadata::private(
            "Sign In | VL Rental",
            "Sign in to your VL Rental account.",
            "/login",
        ),
        Route::Register {} => SeoMetadata::private(
            "Create Account | VL Rental",
            "Create a VL Rental account.",
            "/register",
        ),
        Route::AuthCallback {} => SeoMetadata::private(
            "Signing In | VL Rental",
            "Completing secure sign in.",
            "/auth/callback",
        ),
        Route::Account {} => SeoMetadata::private(
            "My Account | VL Rental",
            "Manage your VL Rental account and bookings.",
            "/account",
        ),
        Route::Admin {} => SeoMetadata::private(
            "Administration | VL Rental",
            "VL Rental administration.",
            "/admin",
        ),
    }
}

#[component]
fn App() -> Element {
    // Keep the statically injected route styles reachable as a single bundle
    // dependency even though page components no longer create dynamic links.
    let _route_styles = [
        MAIN_CSS,
        ABOUT_CSS,
        PARKS_CSS,
        CHECKOUT_CSS,
        CONFIRMED_CSS,
        CONTACT_CSS,
        DELIVERY_CSS,
        RV_DETAIL_CSS,
        RV_SALES_CSS,
        TERMS_CSS,
        FAQ_CSS,
    ];
    rsx! {
        document::Script { src: PARALLAX_JS }
        Router::<Route> {}
    }
}

#[component]
fn SiteShell() -> Element {
    let booking_launch_request = use_signal(|| false);
    let auth_session = use_signal(api::current_user);
    let cookie_consent = use_signal(saved_cookie_consent);
    let sale_seo = use_signal(|| None::<(String, api::sales::Listing)>);
    use_context_provider(|| BookingLaunchRequest(booking_launch_request));
    use_context_provider(|| AuthSession(auth_session));
    use_context_provider(|| CookieConsentContext(cookie_consent));
    use_context_provider(|| SaleSeoContext(sale_seo));

    rsx! {
        SeoHead {}
        AuthSessionBridge {}
        div { class: "site-shell",
            Header {}
            main { class: "site-main", Outlet::<Route> {} }
            Footer {}
            CookieConsentBanner {}
        }
    }
}

#[component]
fn SeoHead() -> Element {
    let route = use_route::<Route>();
    let sale_seo = use_context::<SaleSeoContext>().0;
    let mut metadata = seo_metadata(&route);
    if let Route::RvSaleDetail { sale_id } = &route {
        if let Some((id, listing)) = sale_seo
            .read()
            .as_ref()
            .filter(|(id, listing)| id == sale_id && listing.status == "published")
        {
            metadata = sale_detail_metadata(id, listing);
        }
    }

    use_effect(use_reactive((&metadata,), move |(metadata,)| {
        let Some(document) = web_sys::window().and_then(|window| window.document()) else {
            return;
        };

        document.set_title(&metadata.title);
        if let Ok(Some(root)) = document.query_selector("html") {
            let _ = root.set_attribute("lang", "en-CA");
        }

        let upsert_meta = |selector: &str, attribute: &str, key: &str, content: &str| {
            let element = document
                .query_selector(selector)
                .ok()
                .flatten()
                .or_else(|| {
                    let element = document.create_element("meta").ok()?;
                    element.set_attribute(attribute, key).ok()?;
                    let head = document.query_selector("head").ok().flatten()?;
                    head.append_child(&element).ok()?;
                    Some(element)
                });

            if let Some(element) = element {
                let _ = element.set_attribute("content", content);
            }
        };

        upsert_meta(
            "meta[name='description']",
            "name",
            "description",
            &metadata.description,
        );
        upsert_meta("meta[name='robots']", "name", "robots", metadata.robots);
        upsert_meta(
            "meta[property='og:title']",
            "property",
            "og:title",
            &metadata.title,
        );
        upsert_meta(
            "meta[property='og:description']",
            "property",
            "og:description",
            &metadata.description,
        );
        upsert_meta(
            "meta[property='og:url']",
            "property",
            "og:url",
            &metadata.canonical,
        );
        upsert_meta(
            "meta[property='og:image']",
            "property",
            "og:image",
            &metadata.image,
        );
        upsert_meta(
            "meta[name='twitter:image']",
            "name",
            "twitter:image",
            &metadata.image,
        );
        upsert_meta(
            "meta[name='twitter:title']",
            "name",
            "twitter:title",
            &metadata.title,
        );
        upsert_meta(
            "meta[name='twitter:description']",
            "name",
            "twitter:description",
            &metadata.description,
        );

        let canonical = document
            .query_selector("link[rel='canonical']")
            .ok()
            .flatten()
            .or_else(|| {
                let element = document.create_element("link").ok()?;
                element.set_attribute("rel", "canonical").ok()?;
                let head = document.query_selector("head").ok().flatten()?;
                head.append_child(&element).ok()?;
                Some(element)
            });
        if let Some(canonical) = canonical {
            let _ = canonical.set_attribute("href", &metadata.canonical);
        }
    }));

    rsx! {}
}

fn sale_detail_metadata(sale_id: &str, listing: &api::sales::Listing) -> SeoMetadata {
    let mut metadata = SeoMetadata::indexed(
        format!("{} for Sale | VL Rental", listing.title),
        listing.summary.chars().take(160).collect::<String>(),
        "/rv-sales/listing",
    );
    metadata.canonical = format!(
        "{SITE_URL}{}",
        Route::RvSaleDetail {
            sale_id: sale_id.into()
        }
    );
    if let Some(photo) = listing.photos.first() {
        metadata.image = photo.source_url.clone();
    }
    metadata
}

#[component]
fn LegacyRvSaleDetail(sale_id: String) -> Element {
    use_effect(move || {
        if let Some(window) = web_sys::window() {
            let target = if uuid::Uuid::parse_str(&sale_id).is_ok() {
                Route::RvSaleDetail {
                    sale_id: sale_id.clone(),
                }
                .to_string()
            } else {
                Route::RvSales {}.to_string()
            };
            let _ = window.location().replace(&target);
        }
    });
    rsx! {}
}

#[component]
fn AuthSessionBridge() -> Element {
    let compatibility_callback = matches!(use_route::<Route>(), Route::AuthCallback {});
    use_effect(move || {
        spawn(async move {
            let result = api::finish_google_sign_in().await;
            match result {
                Ok(Some(path)) => {
                    if let Some(window) = web_sys::window() {
                        let _ = window.location().replace(&api::auth_completion_url(&path));
                    }
                }
                Ok(None) if compatibility_callback => {
                    let path = api::take_auth_return().unwrap_or_else(|| "/".to_string());
                    if api::take_google_auth_pending() {
                        api::request_inline_auth(
                            false,
                            Some("Google sign in was not completed. Please try again."),
                        );
                    }
                    if let Some(window) = web_sys::window() {
                        let _ = window.location().replace(&api::auth_completion_url(&path));
                    }
                }
                Err(message) => {
                    let _ = api::take_google_auth_pending();
                    let path = api::take_auth_return().unwrap_or_else(|| "/".to_string());
                    api::request_inline_auth(false, Some(&message));
                    if let Some(window) = web_sys::window() {
                        let _ = window.location().replace(&api::auth_completion_url(&path));
                    }
                }
                Ok(None) => {}
            }
        });
    });
    rsx! {}
}

#[cfg(test)]
mod seo_tests {
    use super::*;

    #[test]
    fn park_links_use_the_canonical_trailing_slash_path() {
        let hub = Route::ParksInOurRange {};
        assert_eq!(hub.to_string(), "/parks-in-our-range/");
        assert_eq!(seo_metadata(&hub).canonical, format!("{SITE_URL}{hub}"));
        assert!("/parks-in-our-range".parse::<Route>().unwrap() == hub);

        for slug in [
            "bear-creek",
            "fintry",
            "ellison",
            "kekuli-bay",
            "okanagan-lake",
            "okanagan-falls",
            "vaseux-lake",
            "swiws",
            "shuswap-lake",
            "herald",
        ] {
            let route = Route::ParkDetail { slug: slug.into() };
            assert_eq!(route.to_string(), format!("/parks/{slug}/"));
            assert_eq!(seo_metadata(&route).canonical, format!("{SITE_URL}{route}"));
            assert!(format!("/parks/{slug}").parse::<Route>().unwrap() == route);
        }
    }

    #[test]
    fn public_rv_pages_have_unique_indexable_metadata() {
        for listing in data::rv_listings() {
            let metadata = seo_metadata(&Route::RvDetail {
                slug: listing.slug.to_string(),
            });

            assert!(metadata.robots.starts_with("index,follow"));
            assert_eq!(
                metadata.canonical,
                format!("{SITE_URL}/rv/{}/", listing.slug)
            );
            assert!(metadata.title.contains(listing.title));
        }
    }

    #[test]
    fn api_rv_aliases_publish_the_existing_short_canonical_urls() {
        let metadata = seo_metadata(&Route::RvDetail {
            slug: "brand-new-jayco-26ft-5th-wheel-3".into(),
        });

        assert_eq!(metadata.canonical, format!("{SITE_URL}/rv/jayco26/"));
        assert!(metadata.title.contains("Jayco"));
        assert!(metadata.description.contains("26 ft model"));
        assert!(metadata.description.contains("30 ft"));

        let metadata = seo_metadata(&Route::RvDetail {
            slug: "forest-river-rockwood-19-ft".into(),
        });

        assert_eq!(
            metadata.canonical,
            format!("{SITE_URL}/rv/2014-forest-river-rockwood/")
        );
        assert!(metadata.title.contains("18 ft Model"));
        assert!(metadata.description.contains("18 ft model"));
        assert!(metadata.description.contains("21 ft"));

        for (slug, capacity, length) in [
            ("2015-keystone-bullet-272bhs-bunk-bed", "eight", "30 ft"),
            (
                "brand-new-open-range-conventional-26-bhs-bunk-bed-1",
                "eight",
                "30 ft",
            ),
            (
                "brand-new-highland-ridge-open-range-26bhs-bunk-bed-2",
                "eight",
                "30 ft",
            ),
            (
                "keystone-outback-ultra-lite-family-trailer-with-kids-room",
                "six",
                "31 ft",
            ),
        ] {
            let metadata = seo_metadata(&Route::RvDetail { slug: slug.into() });
            assert!(metadata.description.contains(capacity));
            assert!(metadata.description.contains(length));
        }
    }

    #[test]
    fn public_routes_render_the_same_trailing_slash_urls_as_their_canonicals() {
        let routes = vec![
            Route::Contact {},
            Route::About {},
            Route::ParksInOurRange {},
            Route::ParkDetail {
                slug: "bear-creek".into(),
            },
            Route::RvDetail {
                slug: "2025-open-range-1".into(),
            },
            Route::Delivery {},
            Route::RvSales {},
            Route::Terms {},
            Route::Faq {},
            Route::Privacy {},
        ];

        for route in routes {
            assert!(route.to_string().ends_with('/'));
            assert_eq!(seo_metadata(&route).canonical, format!("{SITE_URL}{route}"));
        }

        assert!(
            "/rv/2025-open-range-1".parse::<Route>().unwrap()
                == Route::RvDetail {
                    slug: "2025-open-range-1".into()
                }
        );
        assert!("/contact".parse::<Route>().unwrap() == Route::Contact {});
    }

    #[test]
    fn dynamically_created_rv_pages_remain_indexable() {
        let slug = "admin-created-rv";
        let metadata = seo_metadata(&Route::RvDetail { slug: slug.into() });

        assert!(metadata.robots.starts_with("index,follow"));
        assert_eq!(metadata.canonical, format!("{SITE_URL}/rv/{slug}/"));
        assert!(metadata.title.contains("RV Rental"));
    }

    #[test]
    fn sale_permalinks_round_trip_and_unavailable_listings_are_not_indexed() {
        let sale_id = "6df950db-7844-495e-870a-d438e3dcf801";
        let route = Route::RvSaleDetail {
            sale_id: sale_id.into(),
        };
        let permalink = format!("/rv-sales/{sale_id}/");
        assert_eq!(route.to_string(), permalink);
        assert!(permalink.parse::<Route>().unwrap() == route);
        let metadata = seo_metadata(&route);
        assert_eq!(metadata.canonical, format!("{SITE_URL}{permalink}"));
        assert_eq!(metadata.robots, "noindex,nofollow");
        assert!(booking_launch_requires_home(&route));
    }

    #[test]
    fn published_sale_metadata_uses_its_own_title_description_and_photo() {
        let listing: api::sales::Listing = serde_json::from_value(serde_json::json!({
            "sale_id":"6df950db-7844-495e-870a-d438e3dcf801", "title":"Travel trailer & family RV",
            "model_year":2015,"manufacturer":"Test","model":"Family","rv_type":"travel_trailer",
            "length_ft":"24.5","sleeps":4,"condition":"used","location":"Kelowna, BC","price":"20500.00",
            "summary":"é".repeat(200),"description":"Full sale description","status":"published",
            "sort_order":0,"updated_at":"2026-10-01T00:00:00Z",
            "photos":[{"photo_id":"photo","source_url":"https://api.vlrental.ca/photo.webp","alt_text":"Exterior","sort_order":0}]
        })).unwrap();
        let metadata = sale_detail_metadata(&listing.sale_id, &listing);
        assert_eq!(
            metadata.title,
            "Travel trailer & family RV for Sale | VL Rental"
        );
        assert_eq!(metadata.description.chars().count(), 160);
        assert!(metadata.robots.starts_with("index,follow"));
        assert_eq!(metadata.image, listing.photos[0].source_url);
        assert_eq!(
            metadata.canonical,
            format!("{SITE_URL}/rv-sales/{}/", listing.sale_id)
        );
    }

    #[test]
    fn account_and_transaction_pages_are_not_indexed() {
        let private_routes = [
            Route::Checkout {},
            Route::Confirmed {},
            Route::Login {},
            Route::Register {},
            Route::AuthCallback {},
            Route::Account {},
            Route::Admin {},
        ];

        for route in private_routes {
            assert_eq!(seo_metadata(&route).robots, "noindex,nofollow");
        }
    }

    #[test]
    fn global_booking_cta_stays_on_home_and_routes_every_other_page_home() {
        assert!(!booking_launch_requires_home(&Route::Home {}));

        let non_home_routes = [
            Route::Catalog {},
            Route::RvDetail {
                slug: "missing-rv".into(),
            },
            Route::Checkout {},
            Route::Confirmed {},
            Route::Contact {},
            Route::About {},
            Route::ParksInOurRange {},
            Route::ParkDetail {
                slug: "bear-creek".into(),
            },
            Route::Delivery {},
            Route::RvSales {},
            Route::Terms {},
            Route::Faq {},
            Route::Privacy {},
            Route::Login {},
            Route::Register {},
            Route::AuthCallback {},
            Route::Account {},
            Route::Admin {},
        ];

        for route in non_home_routes {
            assert!(booking_launch_requires_home(&route), "route: {route}");
        }
    }
}
