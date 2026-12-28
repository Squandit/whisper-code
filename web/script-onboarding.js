const { animate, stagger, createTimeline } = anime;

const next = document.querySelector(".button");

next.addEventListener("click", () => {
    animate(".welcome-text, .styled-wrapper, .below-welcome-text", {
        opacity: 0,
        x: -150,
        duration: 500,
        ease: "inQuad",
        delay: stagger(100),
        onComplete: () => {
            window.location.href = "setup.html";
        }
    })
});

const intro = createTimeline({
    defaults: { duration: 600, ease: "outQuad" }
});

intro
    .add(".welcome-text", { opacity: [0, 1], x: [150, 0] })
    .add(".below-welcome-text", { opacity: [0, 1], x: [30, 0] }, "+=300")
    .add(".styled-wrapper", { opacity: [0, 1], x: [150, 0] }, "+=50");
