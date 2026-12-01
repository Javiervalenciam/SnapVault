use criterion::{Criterion, criterion_group, criterion_main};
use snapvault_core::{UrlRouter, sanitize_windows_filename};
use std::hint::black_box;

fn bench_url_router(c: &mut Criterion) {
    c.bench_function("router_classify_four_platforms", |b| {
        b.iter(|| {
            let _ =
                UrlRouter::classify(black_box("https://x.com/rustlang/status/1858001234567890"));
            let _ = UrlRouter::classify(black_box("https://www.instagram.com/reel/DC3xYzAbCdE/"));
            let _ = UrlRouter::classify(black_box("https://vm.tiktok.com/ZMh987654/"));
            let _ = UrlRouter::classify(black_box("https://fb.watch/vQp9LmN2xZ/"));
        });
    });

    c.bench_function("sanitize_windows_filename", |b| {
        b.iter(|| {
            sanitize_windows_filename(
                black_box("CON: Mi Vídeo Increíble * 2026 | Parte 1?.mp4..."),
                black_box("fallback"),
            )
        });
    });
}

criterion_group!(benches, bench_url_router);
criterion_main!(benches);
