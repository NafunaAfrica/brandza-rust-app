//! Maud templates. Everything renders to type-checked HTML in Rust; modals and
//! the CTA form are HTMX partials returned by dedicated routes.

use maud::{html, Markup, PreEscaped, DOCTYPE};

use crate::content::{self, SERVICES, STATS, TAGLINE};

pub const SITE_URL: &str = "https://brandza.africa";
const OG_IMAGE: &str = "https://brandza.africa/static/img/og.jpg";
const DESC: &str = "Book Zaza, the African Queen — a multilingual International Master of Ceremonies, communications strategist and documentary producer serving presidential, diplomatic, corporate and social events across Africa and beyond.";

const JSON_LD: &str = r#"{
  "@context": "https://schema.org",
  "@type": "ProfessionalService",
  "name": "BrandZa Communications",
  "url": "https://brandza.africa",
  "image": "https://brandza.africa/static/img/og.jpg",
  "logo": "https://brandza.africa/static/img/logo.svg",
  "description": "Master of ceremonies, corporate communications, documentary production and cultural & wildlife advocacy, led by Zaza the African Queen.",
  "email": "brandza.com@gmail.com",
  "telephone": "+263779943730",
  "address": { "@type": "PostalAddress", "streetAddress": "6151 Mangwende Drive East, Highfields", "addressLocality": "Harare", "addressCountry": "ZW" },
  "sameAs": ["https://www.instagram.com/zazaliciousone", "https://x.com/zazaliciousone"],
  "founder": {
    "@type": "Person",
    "name": "Nonkululeko Zandile Ndlovu",
    "alternateName": "Zaza the African Queen",
    "jobTitle": "International Master of Ceremonies & Communications Strategist"
  }
}"#;

/// A thin Ndebele-beadwork-inspired divider bar.
fn bead_bar() -> Markup {
    html! {
        div."h-1.5 w-full" style="background:repeating-linear-gradient(90deg,#C1272D 0 14px,#F7941D 14px 28px,#D4AF37 28px 42px,#009A44 42px 56px,#0057B7 56px 70px);" {}
    }
}

/// Page shell: <head>, fonts, vendored scripts, and the modal mount point.
fn layout(title: &str, body: Markup) -> Markup {
    html! {
        (DOCTYPE)
        html lang="en" class="scroll-smooth" {
            head {
                meta charset="utf-8";
                meta name="viewport" content="width=device-width, initial-scale=1";
                title { (title) }
                meta name="description" content=(DESC);
                meta name="keywords" content="Master of Ceremonies, MC Zaza, BrandZa Communications, corporate communications, documentary production, cultural ambassador, wildlife advocacy, Zimbabwe, Harare, diplomacy, event host";
                meta name="author" content="BrandZa Communications";
                meta name="robots" content="index, follow";
                meta name="theme-color" content="#123F2A";
                link rel="canonical" href=(SITE_URL);

                // Open Graph
                meta property="og:type" content="website";
                meta property="og:site_name" content="BrandZa Communications";
                meta property="og:title" content=(title);
                meta property="og:description" content=(DESC);
                meta property="og:url" content=(SITE_URL);
                meta property="og:image" content=(OG_IMAGE);
                meta property="og:image:width" content="1200";
                meta property="og:image:height" content="630";
                meta property="og:image:alt" content="Zaza, the African Queen — BrandZa Communications";
                meta property="og:locale" content="en_US";

                // Twitter Card
                meta name="twitter:card" content="summary_large_image";
                meta name="twitter:title" content=(title);
                meta name="twitter:description" content=(DESC);
                meta name="twitter:image" content=(OG_IMAGE);
                meta name="twitter:site" content="@zazaliciousone";

                link rel="icon" type="image/svg+xml" href="/static/img/logo-solo.svg";
                link rel="stylesheet" href="/static/css/app.css";
                script type="application/ld+json" { (PreEscaped(JSON_LD)) }
                script src="/static/vendor/htmx.min.js" defer {}
                script src="/static/vendor/alpine.min.js" defer {}
            }
            body."bg-brand-ivory text-brand-ink font-sans antialiased" {
                (body)
                // Modal mount: HTMX swaps fragments in here.
                div id="modal-root" {}
            }
        }
    }
}

fn nav() -> Markup {
    html! {
        // Transparent and seamless over the hero; fades into a solid green bar
        // once the visitor scrolls. Alpine watches the window scroll position.
        header x-data="{ scrolled: false }"
            "@scroll.window"="scrolled = window.scrollY > 40"
            class="fixed top-0 inset-x-0 z-40 transition-all duration-300"
            ":class"="scrolled ? 'bg-brand-green/95 backdrop-blur shadow-lg' : 'bg-transparent'" {
            nav."max-w-7xl mx-auto px-6 h-20 flex items-center justify-between" {
                a href="#top" class="flex items-center gap-3" {
                    img src="/static/img/logo-solo.svg" alt="BrandZa" class="h-11 w-auto";
                    span."text-brand-ivory font-serif text-xl tracking-wide" { "Brand" span."text-brand-gold"{"Za"} }
                }
                div."hidden md:flex items-center gap-8 text-sm text-brand-ivory/90" {
                    a href="#about" class="hover:text-brand-gold transition" { "About" }
                    a href="#services" class="hover:text-brand-gold transition" { "Services" }
                    a href="#impact" class="hover:text-brand-gold transition" { "Impact" }
                    a href="#book" class="rounded-full bg-brand-gold text-brand-greendark font-semibold px-5 py-2 hover:bg-brand-golddark transition" { "Book Zaza" }
                }
            }
        }
    }
}

fn hero() -> Markup {
    html! {
        section id="top" class="relative min-h-screen flex items-center overflow-hidden" {
            div."absolute inset-0" {
                img src="/static/img/hero.png" alt="Zaza, the African Queen" class="w-full h-full object-cover object-center";
                div."absolute inset-0" style="background:linear-gradient(90deg,rgba(18,63,42,0.92) 0%,rgba(18,63,42,0.72) 45%,rgba(18,63,42,0.15) 100%);" {}
            }
            div."relative z-10 max-w-7xl mx-auto px-6 pt-28 pb-16" {
                div."max-w-2xl" {
                    span."inline-block text-brand-gold tracking-[0.35em] text-xs font-semibold uppercase mb-5" { "BrandZa Communications" }
                    h1."font-serif text-brand-ivory text-5xl sm:text-6xl lg:text-7xl leading-[1.05]" {
                        "Storytelling with " span."text-brand-gold"{"royal"} " presence."
                    }
                    p."mt-6 text-lg text-brand-ivory/85 leading-relaxed" {
                        "Meet Zaza — the African Queen. A multilingual International Master of Ceremonies, "
                        "broadcaster and communications strategist bringing over 25 years of diplomacy, "
                        "culture and impact to the world's stage."
                    }
                    p."mt-4 font-serif italic text-brand-gold text-xl" { "“" (TAGLINE) "”" }
                    div."mt-9 flex flex-wrap gap-4" {
                        a href="#book" class="rounded-full bg-brand-gold text-brand-greendark font-semibold px-8 py-3.5 shadow-lg hover:bg-brand-golddark transition" { "Book an engagement" }
                        a href="#services" class="rounded-full border border-brand-ivory/40 text-brand-ivory px-8 py-3.5 hover:bg-brand-ivory/10 transition" { "Explore services" }
                    }
                }
            }
            div."absolute bottom-0 inset-x-0" { (bead_bar()) }
        }
    }
}

fn about() -> Markup {
    html! {
        section id="about" class="py-24 bg-brand-ivory" {
            div."max-w-7xl mx-auto px-6 grid lg:grid-cols-2 gap-14 items-center" {
                div."relative" {
                    div."absolute -inset-3 rounded-3xl bg-brand-green/10" {}
                    div."absolute -bottom-4 -right-4 h-28 w-28 rounded-full" style="background:repeating-linear-gradient(45deg,#C1272D 0 8px,#D4AF37 8px 16px,#009A44 16px 24px);opacity:0.85;" {}
                    img src="/static/img/zaza.png" alt="Nonkululeko Zandile Ndlovu" class="relative rounded-3xl shadow-2xl w-full object-cover";
                }
                div {
                    span."text-brand-green tracking-[0.3em] text-xs font-semibold uppercase" { "Who she is" }
                    h2."font-serif text-4xl sm:text-5xl text-brand-greendark mt-3" { "Zaza, the Zazalicious One" }
                    p."mt-6 text-lg leading-relaxed text-brand-ink/80" {
                        "Nonkululeko Zandile Ndlovu is a seasoned radio and television broadcaster, "
                        "communications strategist and finance expert. She serves as Presidential MC "
                        "for the Zimbabwe Presidium, a Cultural Ambassador and a Wild Africa Global "
                        "Ambassador — recognised across the continent for her Ndebele-inspired regalia "
                        "and pride in her Ndlovu (elephant) totem."
                    }
                    ul."mt-6 space-y-3 text-brand-ink/80" {
                        @for cred in ["MSc International Trade & Diplomacy — University of Zimbabwe",
                                      "BBA Finance — Solusi University",
                                      "IVLP Media Entrepreneurship Fellow (USA)",
                                      "Women in News Africa Accelerator Fellow"] {
                            li."flex gap-3" { span."text-brand-gold"{"◆"} span{(cred)} }
                        }
                    }
                    button."mt-8 inline-flex items-center gap-2 text-brand-green font-semibold hover:text-brand-gold transition"
                        hx-get="/modal/about" hx-target="#modal-root" hx-swap="innerHTML" {
                        "Read her full story" span{"→"}
                    }
                }
            }
        }
    }
}

fn services() -> Markup {
    html! {
        section id="services" class="py-24 bg-brand-greendark relative" {
            div."max-w-7xl mx-auto px-6" {
                div."text-center max-w-2xl mx-auto" {
                    span."text-brand-gold tracking-[0.3em] text-xs font-semibold uppercase" { "What we offer" }
                    h2."font-serif text-4xl sm:text-5xl text-brand-ivory mt-3" { "Services & expertise" }
                    p."mt-4 text-brand-ivory/70" { "From the presidential podium to the edit suite — a full spectrum of communications craft." }
                }
                div."mt-14 grid sm:grid-cols-2 lg:grid-cols-3 gap-6" {
                    @for s in SERVICES {
                        div."group rounded-2xl bg-brand-ivory/5 border border-brand-ivory/10 p-7 hover:bg-brand-ivory/10 hover:border-brand-gold/40 transition" {
                            div."text-4xl" { (s.icon) }
                            h3."mt-4 font-serif text-2xl text-brand-ivory" { (s.title) }
                            p."mt-2 text-brand-ivory/70 leading-relaxed" { (s.tagline) }
                            button."mt-5 inline-flex items-center gap-2 text-brand-gold font-semibold text-sm hover:gap-3 transition-all"
                                hx-get={"/modal/"(s.slug)} hx-target="#modal-root" hx-swap="innerHTML" {
                                "Learn more" span{"→"}
                            }
                        }
                    }
                }
            }
        }
    }
}

fn impact() -> Markup {
    html! {
        section id="impact" class="py-24 bg-brand-ivory" {
            div."max-w-7xl mx-auto px-6" {
                div."text-center" {
                    span."text-brand-green tracking-[0.3em] text-xs font-semibold uppercase" { "Impact in numbers" }
                    h2."font-serif text-4xl sm:text-5xl text-brand-greendark mt-3" { "A record of distinction" }
                }
                div."mt-14 grid grid-cols-2 lg:grid-cols-3 gap-8" {
                    @for st in STATS {
                        div."text-center rounded-2xl border border-brand-green/15 bg-white/50 py-10 px-4" {
                            div."font-serif text-5xl text-brand-green" { (st.value) }
                            div."mt-2 text-sm text-brand-ink/70 uppercase tracking-wide" { (st.label) }
                        }
                    }
                }
            }
        }
    }
}

fn quote() -> Markup {
    html! {
        section class="relative py-24 bg-brand-green" {
            (bead_bar())
            div."max-w-4xl mx-auto px-6 text-center py-8" {
                div."text-6xl font-serif text-brand-gold leading-none" { "“" }
                p."font-serif text-3xl sm:text-4xl text-brand-ivory leading-snug" {
                    "Memorable, laughter, inspiring — every stage becomes a celebration of who we are."
                }
                p."mt-8 text-brand-gold tracking-[0.3em] text-sm uppercase" { "Siyabonga · Tinotenda · Thank You" }
                p."mt-1 text-brand-ivory/60" { "— Zaza, the African Queen" }
            }
            (bead_bar())
        }
    }
}

/// The CTA / booking form. Posts via HTMX; the server swaps in a result fragment.
fn book() -> Markup {
    html! {
        section id="book" class="py-24 bg-brand-ivory" {
            div."max-w-3xl mx-auto px-6" {
                div."text-center" {
                    span."text-brand-green tracking-[0.3em] text-xs font-semibold uppercase" { "Get in touch" }
                    h2."font-serif text-4xl sm:text-5xl text-brand-greendark mt-3" { "Book Zaza for your event" }
                    p."mt-4 text-brand-ink/70" { "Tell us about your occasion and the BrandZa team will be in touch." }
                }
                div."mt-10 rounded-3xl bg-white shadow-xl border border-brand-green/10 p-8 sm:p-10" {
                    (contact_form())
                }
                (contact_details())
            }
        }
    }
}

/// Just the form fields — re-used so we can re-render on validation error.
pub fn contact_form() -> Markup {
    html! {
        form id="contact-form" hx-post="/api/contact" hx-target="#contact-form" hx-swap="outerHTML" class="space-y-5" {
            div."grid sm:grid-cols-2 gap-5" {
                label."block" {
                    span."text-sm font-semibold text-brand-ink/80" { "Name *" }
                    input name="name" required placeholder="Your full name"
                        class="mt-1 w-full rounded-xl border border-brand-green/20 px-4 py-3 focus:border-brand-gold focus:ring-2 focus:ring-brand-gold/30 outline-none";
                }
                label."block" {
                    span."text-sm font-semibold text-brand-ink/80" { "Email *" }
                    input type="email" name="email" required placeholder="you@example.com"
                        class="mt-1 w-full rounded-xl border border-brand-green/20 px-4 py-3 focus:border-brand-gold focus:ring-2 focus:ring-brand-gold/30 outline-none";
                }
            }
            label."block" {
                span."text-sm font-semibold text-brand-ink/80" { "Organisation" }
                input name="organization" placeholder="Company, ministry or host"
                    class="mt-1 w-full rounded-xl border border-brand-green/20 px-4 py-3 focus:border-brand-gold focus:ring-2 focus:ring-brand-gold/30 outline-none";
            }
            label."block" {
                span."text-sm font-semibold text-brand-ink/80" { "Tell us about your event *" }
                textarea name="message" required rows="4" placeholder="Date, venue, type of engagement…"
                    class="mt-1 w-full rounded-xl border border-brand-green/20 px-4 py-3 focus:border-brand-gold focus:ring-2 focus:ring-brand-gold/30 outline-none" {}
            }
            button type="submit" class="w-full rounded-full bg-brand-green text-brand-ivory font-semibold py-4 hover:bg-brand-greendark transition" {
                span."htmx-indicator-hide" { "Send enquiry" }
            }
        }
    }
}

/// Returned after a successful submission (replaces the form).
pub fn contact_success(name: &str) -> Markup {
    html! {
        div."text-center py-8" {
            div."mx-auto h-16 w-16 rounded-full bg-brand-green/10 flex items-center justify-center text-3xl" { "✓" }
            h3."mt-5 font-serif text-2xl text-brand-greendark" { "Thank you, " (name) "!" }
            p."mt-2 text-brand-ink/70" { "Your enquiry has reached the BrandZa team. We'll be in touch very soon." }
        }
    }
}

/// Returned on validation failure (re-renders the form with an error banner).
pub fn contact_error(msg: &str) -> Markup {
    html! {
        div {
            div."mb-5 rounded-xl bg-bead-red/10 border border-bead-red/30 text-bead-red px-4 py-3 text-sm" { (msg) }
            (contact_form())
        }
    }
}

fn contact_details() -> Markup {
    html! {
        div."mt-8 grid sm:grid-cols-3 gap-4 text-center text-sm" {
            div."rounded-xl bg-white/60 border border-brand-green/10 p-4" {
                div."text-brand-gold text-xl" { "✉" }
                a href="mailto:brandza.com@gmail.com" class="block mt-1 text-brand-ink/80 hover:text-brand-green" { "brandza.com@gmail.com" }
            }
            div."rounded-xl bg-white/60 border border-brand-green/10 p-4" {
                div."text-brand-gold text-xl" { "☎" }
                a href="tel:+263779943730" class="block mt-1 text-brand-ink/80 hover:text-brand-green" { "+263 779 943 730" }
            }
            div."rounded-xl bg-white/60 border border-brand-green/10 p-4" {
                div."text-brand-gold text-xl" { "◎" }
                span."block mt-1 text-brand-ink/80" { "@zazaliciousone" }
            }
        }
    }
}

fn footer() -> Markup {
    html! {
        footer."bg-brand-greendark text-brand-ivory/70" {
            (bead_bar())
            div."max-w-7xl mx-auto px-6 py-12 flex flex-col sm:flex-row items-center justify-between gap-6" {
                div."flex items-center gap-3" {
                    img src="/static/img/logo-solo.svg" alt="BrandZa" class="h-10 w-auto";
                    div {
                        div."font-serif text-brand-ivory text-lg" { "BrandZa Communications" }
                        div."text-xs" { "6151 Mangwende Drive East · Highfields · Harare" }
                    }
                }
                div."text-sm text-center sm:text-right" {
                    a href="https://brandza.africa" class="hover:text-brand-gold transition" { "brandza.africa" }
                    div."text-xs mt-1 text-brand-ivory/40" { "© 2026 BrandZa Communications. All rights reserved." }
                    div."text-xs mt-1 text-brand-ivory/50" {
                        "Site developed by "
                        a href="https://nafuna.africa" target="_blank" rel="noopener"
                            class="text-brand-gold hover:underline" { "Nafuna Africa" }
                    }
                }
            }
        }
    }
}

/// The full landing page.
pub fn landing() -> Markup {
    layout(
        "BrandZa Communications — Zaza, the African Queen",
        html! {
            (nav())
            main {
                (hero())
                (about())
                (services())
                (impact())
                (quote())
                (book())
            }
            (footer())
        },
    )
}

/// A modal fragment (backdrop + card). Closes by clearing #modal-root.
pub fn modal_fragment(slug: &str) -> Option<Markup> {
    let (title, body) = content::modal(slug)?;
    Some(html! {
        div."fixed inset-0 z-50 flex items-center justify-center p-4"
            onclick="if(event.target===this){this.remove()}" {
            div."absolute inset-0 bg-brand-greendark/70 backdrop-blur-sm" {}
            div."relative max-w-xl w-full bg-brand-ivory rounded-3xl shadow-2xl overflow-hidden" {
                (bead_bar())
                div."p-8" {
                    div."flex items-start justify-between gap-4" {
                        h3."font-serif text-2xl text-brand-greendark" { (title) }
                        button."text-brand-ink/40 hover:text-brand-ink text-2xl leading-none"
                            onclick="document.getElementById('modal-root').innerHTML=''" { "×" }
                    }
                    p."mt-4 text-brand-ink/80 leading-relaxed" { (PreEscaped(body)) }
                    button."mt-6 rounded-full bg-brand-green text-brand-ivory px-6 py-2.5 text-sm font-semibold hover:bg-brand-greendark transition"
                        onclick="document.getElementById('modal-root').innerHTML=''" { "Close" }
                }
            }
        }
    })
}
