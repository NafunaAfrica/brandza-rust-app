//! Static site content, derived from BrandZa Communications' profile documents.
//! Keeping copy here (rather than inline in views) makes it easy to move into
//! SurrealDB / a CMS later without touching the templates.

pub struct Service {
    pub slug: &'static str,
    pub icon: &'static str,
    pub title: &'static str,
    pub tagline: &'static str,
}

pub struct Stat {
    pub value: &'static str,
    pub label: &'static str,
}

pub const TAGLINE: &str = "Memorable. Laughter. Inspiring.";

pub const SERVICES: &[Service] = &[
    Service {
        slug: "mc-protocol",
        icon: "🎙️",
        title: "Master of Ceremonies & Protocol",
        tagline: "Presidential, SADC, diplomatic and corporate events, hosted with poise.",
    },
    Service {
        slug: "corporate-comms",
        icon: "📣",
        title: "Corporate Communications",
        tagline: "Strategy, external affairs and public relations that move audiences.",
    },
    Service {
        slug: "documentary",
        icon: "🎬",
        title: "Documentary & Broadcast",
        tagline: "Government and corporate documentaries, radio and television production.",
    },
    Service {
        slug: "heritage-wildlife",
        icon: "🐘",
        title: "Cultural Heritage & Wildlife",
        tagline: "Preserving indigenous culture and championing Africa's wild places.",
    },
    Service {
        slug: "srhr-gender",
        icon: "🤝",
        title: "SRHR & Gender Advocacy",
        tagline: "Nationwide outreach on health, rights and inclusivity.",
    },
    Service {
        slug: "trade-diplomacy",
        icon: "🌍",
        title: "Trade & Diplomacy",
        tagline: "International trade practice, protocol and multilingual translation.",
    },
];

pub const STATS: &[Stat] = &[
    Stat { value: "25+", label: "Years of experience" },
    Stat { value: "43", label: "African nations hosted" },
    Stat { value: "33", label: "Airports airing her PSAs" },
    Stat { value: "$1.25M", label: "Fundraised for charity" },
    Stat { value: "10", label: "Provinces toured" },
    Stat { value: "4+", label: "Languages spoken" },
];

/// Rich "read more" content shown in a modal. Returns `(title, html_body)`.
pub fn modal(slug: &str) -> Option<(&'static str, &'static str)> {
    let body = match slug {
        "mc-protocol" => (
            "Master of Ceremonies & Protocol",
            "Zaza is a highly sought-after multilingual International Master of Ceremonies, \
             serving at Presidential, National, SADC, Diplomatic, Corporate and Social events. \
             She is the Presidential MC for the Zimbabwe Presidium and served as Director of \
             Ceremonies for the African Public Procurement Network's 5th General Assembly, \
             hosting 43 African countries alongside the African Development Bank, the World Bank, \
             the Islamic Development Bank, the Asian Infrastructure Investment Bank and the \
             Korea–Africa Economic Cooperation.",
        ),
        "corporate-comms" => (
            "Corporate Communications & External Affairs",
            "A seasoned Corporate Communications Strategist, Zaza shapes external affairs, public \
             relations and reputation for government and corporate clients. With a Master of \
             Science in International Trade and Diplomacy and a Bachelor of Business Administration \
             in Finance, she blends strategic messaging with commercial and political insight.",
        ),
        "documentary" => (
            "Documentary & Broadcast Production",
            "With over 25 years across radio and television, Zaza produces documentaries for \
             government and corporate clients. She has filmed with the Zimbabwe Forestry Commission \
             to end tree poaching and partnered with ZimParks to advocate for conservation — \
             turning current affairs and heritage into compelling broadcast storytelling.",
        ),
        "heritage-wildlife" => (
            "Cultural Heritage & Wildlife Advocacy",
            "A proud custodian of her Ndebele heritage and Ndlovu (elephant) totem, Zaza is the \
             multilingual National Quiz Master for the First Lady of Zimbabwe's National Heritage \
             Cultural Schools Quiz and Gastronomy Programme. As a Wild Africa Global Ambassador, \
             her Public Service Announcements air in 33 international airports championing the \
             preservation of wildlife and their habitats.",
        ),
        "srhr-gender" => (
            "SRHR & Gender Rights Advocacy",
            "Zaza coordinated and mobilised resources for the national COVID-19, GBV and SRHR \
             publicity outreach — a countrywide multimedia campaign with the Ministries of \
             Information, Health and Women Affairs, UN Women's Spotlight Initiative, UNESCO, IOM \
             and leading civil-society partners, advancing health, rights and inclusivity.",
        ),
        "trade-diplomacy" => (
            "International Trade & Diplomacy",
            "An International Trade and Diplomacy practitioner, Zaza represented Zimbabwe at the \
             Antalya Diplomatic Forum 2025 in Türkiye as one of two selected female broadcasters, \
             interviewing foreign affairs ministers on strategic partnerships with African states. \
             She holds French and Portuguese certificates and offers translation services.",
        ),
        "about" => (
            "About Zaza — The African Queen",
            "Nonkululeko Zandile Ndlovu — affectionately known as MC Zaza, the Zazalicious One — \
             is a seasoned broadcaster, communications and finance expert with over 25 years of \
             experience. She is a Diplomacy, Cultural Heritage and Wildlife advocate, an SRHR and \
             Gender Rights champion, and sits on the Transmedia Corporation Board of Directors \
             under the Ministry of Information, Publicity and Broadcasting Services. She is a \
             Fellow of the IVLP Media Entrepreneurship programme (USA) and the Women in News \
             Africa Accelerator. Widely recognised for her Ndebele-inspired traditional dress, \
             she greets the world with pride in her Ndlovu totem.",
        ),
        _ => return None,
    };
    Some(body)
}
