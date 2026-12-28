const { animate, stagger, createTimeline } = anime;

const next = document.querySelector(".button");

next.addEventListener("click", () => {
    const intro = createTimeline({
        defaults: { duration: 500, ease: "inQuad" },
        onComplete: () => {
            window.location.href = "index.html";
        }
    });

    intro
        .add(".top-row", { opacity: [1, 0], x: [0, -150] })
        .add(".mic-test-bar", { opacity: [1, 0], x: [0, -150] }, "-=400")
        .add(".second-row", { opacity: [1, 0], x: [0, -150] }, "-=400")
        .add(".third-row", { opacity: [1, 0], x: [0, -150] }, "-=400")
        .add(".fourth-row", { opacity: [1, 0], x: [0, -150] }, "-=400")
        .add(".styled-wrapper", { opacity: [1, 0], x: [0, -150] }, "-=400");
});

const intro = createTimeline({
    defaults: { duration: 500, ease: "outQuad" }
});

intro
    .add(".top-row", { opacity: [0, 1], x: [150, 0] })
    .add(".mic-test-bar", { opacity: [0, 1], x: [150, 0] }, "-=400")
    .add(".second-row", { opacity: [0, 1], x: [150, 0] }, "-=400")
    .add(".third-row", { opacity: [0, 1], x: [150, 0] }, "-=400")
    .add(".fourth-row", { opacity: [0, 1], x: [150, 0] }, "-=400")
    .add(".styled-wrapper", { opacity: [0, 1], x: [150, 0] }, "+=500");