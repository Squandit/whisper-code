const heatmap = document.querySelector(".heatmap");
const counts = Array.from({ length: 126 }, () => Math.floor(Math.random() * 6));

counts.forEach((count) => {
    const day = document.createElement("div");
    day.style.setProperty("--level", String(Math.min(count, 4)));
    day.className = "day";
    heatmap.append(day);
});