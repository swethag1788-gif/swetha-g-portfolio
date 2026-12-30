use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct ProjectItem {
    pub id: &'static str,
    pub index: &'static str,
    pub title: &'static str,
    pub category: &'static str,
    pub year: &'static str,
    pub summary: &'static str,
    pub details: &'static str,
    pub tags: &'static [&'static str],
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct ExperienceItem {
    pub index: &'static str,
    pub role: &'static str,
    pub organization: &'static str,
    pub period: &'static str,
    pub description: &'static str,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct PortfolioConfig {
    pub name: &'static str,
    pub first_name: &'static str,
    pub role_title: &'static str,
    pub city_country: &'static str,
    pub short_bio: &'static str,
    pub motto: &'static str,
    pub profile_photo_path: &'static str,
    pub resume_pdf_path: &'static str,
    pub whatsapp_number: &'static str,
    pub linkedin_url: &'static str,
    pub github_url: &'static str,
    pub github_username: &'static str,
    pub email: &'static str,
}

pub const CONFIG: PortfolioConfig = PortfolioConfig {
    name: "SWETHA G",
    first_name: "Swetha",
    role_title: "ASPIRING CHARTERED ACCOUNTANT",
    city_country: "Coimbatore, India",
    short_bio: "First-year B.Com student at PSGR Krishnammal College for Women. Focused on commerce, accounting, Tally Prime, and disciplined competitive excellence.",
    motto: "Dream It. Learn It. Achieve It.",
    profile_photo_path: "./assets/swetha-g.jpeg",
    resume_pdf_path: "./assets/Swetha_G_Resume.pdf",
    whatsapp_number: "916281383741",
    linkedin_url: "https://www.linkedin.com/in/swethag2008",
    github_url: "https://github.com/swetha-g-placeholder",
    github_username: "swetha-g-placeholder",
    email: "swetha.g1788@gmail.com",
};

pub const EXPERIENCE_LIST: &[ExperienceItem] = &[
    ExperienceItem {
        index: "01",
        role: "Bachelor of Commerce (B.Com) — First Year",
        organization: "PSGR Krishnammal College for Women",
        period: "Present",
        description: "Building strong foundations in accounting, commerce, financial principles, and analytical problem-solving.",
    },
    ExperienceItem {
        index: "02",
        role: "Tally Prime Certification",
        organization: "Certified Accounting Training",
        period: "Completed",
        description: "Hands-on training in GST-ready bookkeeping, ledger management, voucher entry, and financial reporting.",
    },
    ExperienceItem {
        index: "03",
        role: "National-Level Yoga Competitor",
        organization: "Second Prize Winner",
        period: "Achievement",
        description: "Secured 2nd place at the National-Level Yoga Competition and 3rd place at the District-Level Yoga Competition.",
    },
    ExperienceItem {
        index: "04",
        role: "Student Leader & Volunteer",
        organization: "Seminars, Workshops & Community Service",
        period: "Ongoing",
        description: "Active participant in quiz competitions, leadership initiatives, project presentations, and community volunteering.",
    },
];

pub const PROJECTS_LIST: &[ProjectItem] = &[
    ProjectItem {
        id: "tally-prime",
        index: "01",
        title: "Tally Prime Ledger & Training",
        category: "Commerce",
        year: "2026",
        summary: "Certified practical training in digital accounting workflows, vouchers, and financial statement preparation.",
        details: "Completed structured Tally Prime certification covering company creation, ledger grouping, day-to-day accounting vouchers, trial balance verification, and foundational compliance workflows for modern commerce.",
        tags: &["Tally Prime", "Accounting", "Certification"],
    },
    ProjectItem {
        id: "yoga-national",
        index: "02",
        title: "National-Level Yoga Honors",
        category: "Sports",
        year: "2026",
        summary: "Second Prize at the National-Level Yoga Competition and Third Prize at District Level.",
        details: "Demonstrated precision, endurance, and mental discipline across competitive asana rounds, earning podium finishes at both district and national levels while balancing academic coursework.",
        tags: &["Yoga", "National 2nd", "District 3rd"],
    },
    ProjectItem {
        id: "academic-presentations",
        index: "03",
        title: "Commerce Presentations & Decks",
        category: "Design",
        year: "2026",
        summary: "Visual project presentations crafted with MS PowerPoint and Canva for seminars and workshops.",
        details: "Designed clear, structured seminar decks translating core commerce concepts into readable visual frameworks, combining communication, creativity, and time management.",
        tags: &["Canva", "MS PowerPoint", "Communication"],
    },
    ProjectItem {
        id: "ca-roadmap",
        index: "04",
        title: "CA Ambition & Badminton Track",
        category: "Goals",
        year: "2026",
        summary: "Dual-track roadmap pursuing Chartered Accountancy alongside competitive badminton development.",
        details: "Long-term personal blueprint uniting professional finance ambitions with athletic discipline—continuous learning through online courses, quizzes, and regular badminton training.",
        tags: &["Chartered Accountancy", "Badminton", "Growth"],
    },
];
