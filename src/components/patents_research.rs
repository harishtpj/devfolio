use super::{ScrollAnimate, shared::SectionHeading};
use leptos::prelude::*;
use lucide_leptos::ExternalLink;

#[derive(Clone, Copy)]
#[allow(dead_code)]
enum ResearchEntryType {
    Patent,
    ResearchPaper,
}

impl ResearchEntryType {
    fn label(self) -> &'static str {
        match self {
            Self::Patent => "Patent",
            Self::ResearchPaper => "Research Paper",
        }
    }
}

struct ResearchEntry {
    kind: ResearchEntryType,
    title: &'static str,
    description: &'static str,
    application_number: Option<&'static str>,
    status: Option<&'static str>,
    link: Option<&'static str>,
    link_label: Option<&'static str>,
    image: Option<&'static str>,
    image_alt: Option<&'static str>,
}

static ENTRIES: [ResearchEntry; 1] = [ResearchEntry {
    kind: ResearchEntryType::Patent,
    title: "System for Restricting Operation of Unmanned Aerial Vehicle (UAV) and Method Thereof",
    description: "An ultrasound-based system designed to restrict UAV operation within a defined region. It exploits vulnerabilities in drones' MEMS sensors by emitting ultrasound waves that disrupt sensor functioning, preventing operation inside the restricted zone. Unlike firearm-based countermeasures, this non-destructive method is safe for civilian and industrial areas and helps prevent unauthorized drone intrusion.",
    application_number: Some("202641095670"),
    status: Some("Published"),
    link: Some("https://iprsearch.ipindia.gov.in/PatentSearch/PatentSearch/ViewApplicationStatus"),
    link_label: Some("View patent status"),
    image: Some("assets/skywall.jpg"),
    image_alt: Some("Patent application details and application status"),
}];

#[component]
pub fn PatentsResearch() -> impl IntoView {
    view! {
        <section id="patents-research" class="py-20 px-4">
            <div class="container max-w-5xl">
                <ScrollAnimate>
                    <SectionHeading
                        title="Patents & Research Papers"
                        subtitle=Some(
                            "Selected intellectual property and research contributions.",
                        )
                    />
                </ScrollAnimate>
                <div class="grid gap-6">
                    {ENTRIES
                        .iter()
                        .enumerate()
                        .map(|(index, entry)| {
                            view! {
                                <ScrollAnimate delay=100 + index as u32 * 75 direction="up">
                                    <article class=if entry.image.is_some() {
                                        "grid md:grid-cols-2 overflow-hidden rounded-2xl bg-card border border-border/50 hover-lift"
                                    } else {
                                        "overflow-hidden rounded-2xl bg-card border border-border/50 hover-lift"
                                    }>
                                        <div class="p-6 md:p-8 flex flex-col justify-center">
                                            <span class="inline-flex self-start items-center rounded-full bg-primary/10 px-3 py-1 text-sm font-medium text-primary mb-4">
                                                {entry.kind.label()}
                                            </span>
                                            <h3 class="text-xl md:text-2xl font-semibold mb-4">
                                                {entry.title}
                                            </h3>
                                            <p class="text-muted-foreground mb-6">
                                                {entry.description}
                                            </p>
                                            <dl class="space-y-3 text-sm">
                                                {entry
                                                    .application_number
                                                    .map(|number| {
                                                        view! {
                                                            <div>
                                                                <dt class="font-medium">
                                                                    "Application number"
                                                                </dt>
                                                                <dd class="text-muted-foreground">
                                                                    {number}
                                                                </dd>
                                                            </div>
                                                        }
                                                    })}
                                                {entry
                                                    .status
                                                    .map(|status| {
                                                        view! {
                                                            <div>
                                                                <dt class="font-medium">"Status"</dt>
                                                                <dd class="text-muted-foreground">
                                                                    {status}
                                                                </dd>
                                                            </div>
                                                        }
                                                    })}
                                            </dl>
                                            {entry.link.zip(entry.link_label).map(
                                                |(url, link_label)| {
                                                    view! {
                                                        <a
                                                            href=url
                                                            target="_blank"
                                                            rel="noopener noreferrer"
                                                            class="inline-flex items-center gap-2 self-start mt-6 text-sm font-medium text-primary hover:underline"
                                                        >
                                                            {link_label}
                                                            <ExternalLink />
                                                        </a>
                                                    }
                                                },
                                            )}
                                        </div>
                                        {entry
                                            .image
                                            .map(|image| {
                                                view! {
                                                    <div class="flex min-h-72 items-center justify-center bg-white p-4">
                                                        <img
                                                            src=image
                                                            alt=entry.image_alt.unwrap_or(entry.title)
                                                            loading="lazy"
                                                            class="max-h-[28rem] w-full object-contain"
                                                        />
                                                    </div>
                                                }
                                            })}
                                    </article>
                                </ScrollAnimate>
                            }
                        })
                        .collect_view()}
                </div>
            </div>
        </section>
    }
}
