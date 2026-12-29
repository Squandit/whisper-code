const { animate, stagger, createTimeline } = anime;
const next = document.querySelector(".button");
const { invoke } = window.__TAURI__.core;
const { listen } = window.__TAURI__.event;

/** @type {HTMLSelectElement} */
const mic_select = document.querySelector(".mic");

/** @type {HTMLElement} */
const fill = document.querySelector(".mic-test-fill");

/** @type {HTMLInputElement} */
const name_input = document.querySelector(".input");

next.addEventListener("click", () => {
    if (!name_input.reportValidity()) return;
    const intro = createTimeline({
        defaults: { duration: 500, ease: "inQuad" },
        onComplete: () => {
            /** @type {HTMLInputElement} */
            let dictation_input = document.querySelector('input[name="dictation-mode"]:checked');
            let dictation_mode = dictation_input.value;
            /** @type {HTMLInputElement} */
            let speech_input = document.querySelector('input[name="model"]:checked');
            let speech_model = speech_input.value;
            /** @type {HTMLInputElement} */
            let microphone_input = document.querySelector('input[name="mic-mode"]:checked');
            let microphone_mode = microphone_input.value;
            let microphone = mic_select.value;
            let name = name_input.value;

            invoke("set_preferences", {
                dictation: dictation_mode,
                speech: speech_model,
                microphoneMode: microphone_mode,
                microphone: microphone,
                name: name
            }).then(() => {
                window.location.href = "index.html"
            });
        }
    });

    intro
        .add(".setup", { opacity: [1, 0], x: [0, -150] })
        .add(".setup-small", { opacity: [1, 0], x: [0, -150] }, "-=400")
        .add(".name-row", { opacity: [1, 0], x: [0, -150] }, "-=400")
        .add(".top-row", { opacity: [1, 0], x: [0, -150] }, "-=400")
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
    .add(".setup", { opacity: [0, 1], x: [150, 0] })
    .add(".setup-small", { opacity: [0, 1], x: [150, 0] }, "-=400")
    .add(".name-row", { opacity: [0, 1], x: [150, 0] }, "-=400")
    .add(".top-row", { opacity: [0, 1], x: [150, 0] }, "-=400")
    .add(".mic-test-bar", { opacity: [0, 1], x: [150, 0] }, "-=400")
    .add(".second-row", { opacity: [0, 1], x: [150, 0] }, "-=400")
    .add(".third-row", { opacity: [0, 1], x: [150, 0] }, "-=400")
    .add(".fourth-row", { opacity: [0, 1], x: [150, 0] }, "-=400")
    .add(".styled-wrapper", { opacity: [0, 1], x: [150, 0] }, "+=500");

invoke("get_mics").then((mics) => {
    mic_select.innerHTML = "";

    mics.forEach((mic) => {
        const option = document.createElement("option");
        option.textContent = mic;
        mic_select.append(option);
    })

    invoke("get_input_volume", { mic: mic_select.value });
});

listen("mic-level", (event) => {
    set_level(event.payload);
})


function set_level(percent) {
    fill.style.width = percent + "%";
}

mic_select.addEventListener("change", () => {
    invoke("get_input_volume", { mic: mic_select.value });
})

