use gloo_timers::future::TimeoutFuture;
use leptos::*;
use wasm_bindgen::JsCast;

fn main() {
    console_error_panic_hook::set_once();
    mount_to_body(|| view! { <App/> });
}

#[component]
fn App() -> impl IntoView {
    view! {
        <div class="min-h-screen bg-neutral-950 text-white font-sans">
            <Hero/>
            <Terminal/>
            <Features/>
            <Architecture/>
            <Footer/>
        </div>
    }
}

/* ---- native mouse tracker (replaces leptos_use::use_mouse) ---- */
fn track_mouse() -> (ReadSignal<f64>, ReadSignal<f64>) {
    let (x, set_x) = create_signal(0.0_f64);
    let (y, set_y) = create_signal(0.0_f64);
    let handle = window_event_listener_untyped("mousemove", move |ev| {
        if let Some(me) = ev.dyn_ref::<web_sys::MouseEvent>() {
            set_x.set(me.client_x() as f64);
            set_y.set(me.client_y() as f64);
        }
    });
    on_cleanup(move || handle.remove());
    (x, y)
}

/* ---------------- HERO ---------------- */
#[component]
fn Hero() -> impl IntoView {
    let (mx, my) = track_mouse();

    let transform = move || {
        let win = window();
        let w = win.inner_width().ok().and_then(|v| v.as_f64()).unwrap_or(1200.0).max(1.0);
        let h = win.inner_height().ok().and_then(|v| v.as_f64()).unwrap_or(800.0).max(1.0);
        let rx = ((my.get() / h) - 0.5) * 20.0;
        let ry = ((mx.get() / w) - 0.5) * -20.0;
        format!("perspective(1000px) rotateX({rx:.2}deg) rotateY({ry:.2}deg)")
    };

    view! {
        <section class="relative h-screen w-full flex flex-col items-center justify-center overflow-hidden">
            <div class="hero-grid absolute inset-0 pointer-events-none"></div>

            <div class="relative w-64 h-64 md:w-96 md:h-96 transition-transform duration-100 ease-out"
                 style:transform=transform>
                <div class="absolute inset-0 border-2 border-emerald-500/40 rounded-3xl rotate-45 bg-emerald-900/10"></div>
                <div class="absolute inset-4 border border-emerald-400/30 rounded-2xl -rotate-12"></div>
                <div class="absolute inset-8 border border-emerald-300/20 rounded-xl rotate-12"></div>
                <div class="absolute inset-0 flex items-center justify-center">
                    <div class="glow-dot w-4 h-4 bg-emerald-400 rounded-full animate-pulse"></div>
                </div>
            </div>

            <div class="absolute bottom-16 text-center z-10 px-4">
                <h1 class="text-4xl md:text-7xl font-extrabold tracking-tighter mb-4 text-white">
                    "CUPERTINO " <span class="text-emerald-500">"PERMIT ASSISTANT"</span>
                </h1>
                <p class="text-neutral-400 text-lg md:text-xl mb-8 max-w-xl mx-auto">
                    "Deterministic zoning rules meet local, privacy-first AI."
                    <br/>
                    <span class="font-mono text-sm text-emerald-500/80">"> Initialize compliance audit_"</span>
                </p>
                // TODO: replace with your real Streamlit URL
                <a href="https://your-streamlit-app-url.com" target="_blank" rel="noopener"
                   class="inline-flex items-center gap-2 px-8 py-4 bg-emerald-600 hover:bg-emerald-500 text-white font-semibold rounded-full text-lg transition-all duration-300 shadow-lg hover:-translate-y-1">
                    <span>"Launch Streamlit Demo"</span>
                    <span aria-hidden="true">"→"</span>
                </a>
            </div>
        </section>
    }
}

/* ---------------- TERMINAL ---------------- */
struct TerminalStep { cmd: &'static str, output: &'static str }

const STEPS: &[TerminalStep] = &[
    TerminalStep {
        cmd: "whoami",
        output: "A research-oriented zoning permit assistant for Cupertino land planners.\nMerging deterministic rule evaluation with local, privacy-first AI.",
    },
    TerminalStep {
        cmd: "fetch --compliance",
        output: "Zoning Graph:      Active (JSON Schema)\nRAG Precedents:    FAISS Indexed\nLocal Model:       1.5B Deletion-Tuned (No external APIs)\nUptime:            100% Offline Capable",
    },
    TerminalStep {
        cmd: "ls -la recent_audits/",
        output: "-rw-r--r--  ADU_Setback_Review.pdf\n-rw-r--r--  Density_Variance_Check.json\n-rw-r--r--  Specific_Plan_Override.txt",
    },
];

#[component]
fn Terminal() -> impl IntoView {
    let (step, set_step) = create_signal(0usize);
    let (typed, set_typed) = create_signal(String::new());
    let (show_output, set_show_output) = create_signal(false);

    create_effect(move |_| {
        let i = step.get();
        if i >= STEPS.len() { return; }
        let cmd = STEPS[i].cmd;
        spawn_local(async move {
            for n in 0..=cmd.len() {
                set_typed.set(cmd[..n].to_string());
                TimeoutFuture::new(45).await;
            }
            TimeoutFuture::new(350).await;
            set_show_output.set(true);
            TimeoutFuture::new(1800).await;
            set_typed.set(String::new());
            set_show_output.set(false);
            set_step.update(|s| *s += 1);
        });
    });

    view! {
        <section class="py-24 px-6 md:px-12 bg-neutral-950">
            <div class="max-w-4xl mx-auto">
                <div class="rounded-xl overflow-hidden border border-neutral-800 bg-neutral-900/80 shadow-2xl">
                    <div class="flex items-center gap-2 px-4 py-3 bg-neutral-900 border-b border-neutral-800">
                        <div class="w-3 h-3 rounded-full bg-red-500/80"></div>
                        <div class="w-3 h-3 rounded-full bg-yellow-500/80"></div>
                        <div class="w-3 h-3 rounded-full bg-green-500/80"></div>
                        <span class="ml-4 text-xs text-neutral-500 font-mono">"planner@cupertino: ~/permit-assistant"</span>
                    </div>

                    <div class="p-6 md:p-8 font-mono text-sm md:text-base leading-relaxed min-h-[320px]">
                        {move || {
                            let i = step.get();
                            let typed_now = typed.get();
                            let out = show_output.get();
                            STEPS.iter().enumerate().filter_map(|(idx, s)| {
                                if idx > i { return None; }
                                let done = idx < i;
                                let current = idx == i;
                                let cmd_text = if done { s.cmd.to_string() } else { typed_now.clone() };
                                let cursor = current && !out;
                                let output_visible = done || (current && out);
                                Some(view! {
                                    <div class="mb-6">
                                        <div class="flex items-center gap-2 text-neutral-300">
                                            <span class="text-emerald-400">"➜"</span>
                                            <span class="text-cyan-400">"~"</span>
                                            <span>{cmd_text}</span>
                                            {cursor.then(|| view! {
                                                <span class="inline-block w-2 h-4 bg-neutral-400 animate-pulse"></span>
                                            })}
                                        </div>
                                        {output_visible.then(|| view! {
                                            <div class="mt-2 text-neutral-400 whitespace-pre-line pl-6 border-l-2 border-neutral-800 animate-fade-in">
                                                {s.output}
                                            </div>
                                        })}
                                    </div>
                                })
                            }).collect::<Vec<_>>()
                        }}

                        {move || (step.get() >= STEPS.len()).then(|| view! {
                            <div class="flex items-center gap-2 text-neutral-300">
                                <span class="text-emerald-400">"➜"</span>
                                <span class="text-cyan-400">"~"</span>
                                <span class="inline-block w-2 h-4 bg-neutral-400 animate-pulse"></span>
                            </div>
                        })}
                    </div>
                </div>
                <p class="text-center text-neutral-600 text-xs font-mono mt-6 tracking-widest uppercase">
                    "Engineering with feeling."
                </p>
            </div>
        </section>
    }
}

/* ---------------- FEATURES ---------------- */
#[component]
fn Features() -> impl IntoView {
    let features = [
        ("📐", "Deterministic Zoning Graph", "No AI hallucinations. Core setbacks, density, and overlays are evaluated via strict JSON schema rules."),
        ("🗄️", "Local RAG Precedent Retrieval", "Optional FAISS vector search pulls relevant Cupertino historical precedents. Zero data leaves your machine."),
        ("🔒", "Privacy-First Report Generation", "Powered by a local 1.5B Deletion-Tuned model. Generates plain-English compliance summaries without external API calls."),
    ];
    view! {
        <section class="py-32 px-6 md:px-12 max-w-7xl mx-auto">
            <div class="text-center mb-20">
                <h2 class="text-4xl md:text-6xl font-bold mb-6 tracking-tight text-white">
                    "Get Analyzed. Get Compliant. Get Approved."
                </h2>
                <p class="text-neutral-400 text-xl max-w-2xl mx-auto">
                    "Stop guessing zoning codes. Our assistant combines deterministic graph evaluation with local RAG to deliver instant, hallucination-free compliance reports."
                </p>
            </div>
            <div class="grid md:grid-cols-3 gap-8">
                {features.into_iter().map(|(icon, title, desc)| view! {
                    <div class="group p-8 rounded-2xl bg-neutral-900 border border-neutral-800 hover:border-emerald-500/50 transition-all duration-300 hover:-translate-y-1">
                        <div class="w-12 h-12 bg-emerald-500/10 rounded-lg flex items-center justify-center mb-6 text-2xl group-hover:bg-emerald-500/20 transition-colors">{icon}</div>
                        <h3 class="text-xl font-semibold mb-3 text-white">{title}</h3>
                        <p class="text-neutral-400 leading-relaxed">{desc}</p>
                    </div>
                }).collect::<Vec<_>>()}
            </div>
        </section>
    }
}

/* ---------------- ARCHITECTURE ---------------- */
#[component]
fn Architecture() -> impl IntoView {
    let steps = [
        "1. Input: Upload proposal dimensions and site details via the Streamlit UI.",
        "2. Evaluate: The deterministic zoning graph checks setbacks, height, and specific-plan overrides.",
        "3. Retrieve: (Optional) FAISS index searches local Cupertino precedent documents for edge cases.",
        "4. Generate: The local 1.5B model drafts a unified compliance report. No external network calls.",
    ];
    view! {
        <section class="py-32 bg-neutral-900 relative overflow-hidden">
            <div class="max-w-7xl mx-auto px-6 md:px-12 grid md:grid-cols-2 gap-16 items-center">
                <div>
                    <h2 class="text-4xl md:text-5xl font-bold mb-6 tracking-tight text-white">"Architecture That Builds Trust."</h2>
                    <p class="text-neutral-400 text-lg mb-8 leading-relaxed">
                        "We don't just prompt an LLM and hope for the best. Every audit follows a strict, auditable pipeline designed for municipal reliability."
                    </p>
                    <ul class="space-y-6">
                        {steps.into_iter().map(|point| view! {
                            <li class="flex items-start gap-4 text-neutral-300 font-mono text-sm md:text-base">
                                <span class="mt-1.5 w-2 h-2 bg-emerald-500 rounded-full flex-shrink-0"></span>
                                <span>{point}</span>
                            </li>
                        }).collect::<Vec<_>>()}
                    </ul>
                </div>
                <div class="relative aspect-square rounded-2xl bg-neutral-950 border border-neutral-800 flex items-center justify-center overflow-hidden">
                    <div class="arch-glow absolute inset-0"></div>
                    <div class="text-neutral-600 font-mono text-sm border border-neutral-800 px-6 py-3 rounded-full bg-neutral-900/50">
                        "[ Streamlit UI + FAISS + Local LLM Pipeline ]"
                    </div>
                </div>
            </div>
        </section>
    }
}

/* ---------------- FOOTER ---------------- */
#[component]
fn Footer() -> impl IntoView {
    view! {
        <footer class="py-20 px-6 border-t border-neutral-900 text-center bg-neutral-950">
            <p class="text-neutral-500 mb-4 font-mono text-sm">"Ready to streamline your land planning?"</p>
            <a href="mailto:your-email@example.com" class="text-3xl md:text-5xl font-bold text-white hover:text-emerald-400 transition-colors tracking-tight">
                "your-email@example.com"
            </a>
            <div class="mt-16 flex flex-col md:flex-row justify-center items-center gap-2 md:gap-6 text-neutral-600 font-mono text-xs md:text-sm">
                <span>"© 2026 CUPERTINO PERMIT ASSISTANT"</span>
                <span class="hidden md:inline">"•"</span>
                <a href="https://github.com/danstrk1/cupertino-permit-assistant" target="_blank" rel="noopener" class="hover:text-neutral-400 transition-colors">
                    "View Source on GitHub"
                </a>
            </div>
        </footer>
    }
}