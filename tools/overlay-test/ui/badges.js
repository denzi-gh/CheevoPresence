const PALETTE = { k: "#1a1420", w: "#f4efe2", r: "#d8433b", R: "#8f2430", y: "#f2bb44", Y: "#a86a1c", b: "#4b8fd6", B: "#28508f", g: "#5fae57", G: "#2f6b3c", s: "#c3c8cf", S: "#777f8c", n: "#8a5a34", p: "#b06fc9", P: "#68378a" };
const ICONS = [
  ["#2b4a6b", "............|.......kkk..|......kyyyk.|.....kyk.kyk|.....kyk.kyk|......kyyyk.|.....kyYkk..|....kyYk....|...kyYk.....|..kyyk......|.kyYyk......|..kk.k......"],
  ["#5b2338", "............|..kkk..kkk..|.krrrkkrrrk.|krwwrrrrrrRk|krwrrrrrrrRk|krrrrrrrrrRk|.krrrrrrrRk.|..krrrrrRk..|...krrrRk...|....krRk....|.....kk.....|............"],
  ["#3b5b4a", ".........kkk|........kwsk|.......kwsk.|......kwsk..|.....kwsk...|.kk.kwsk....|.kyksssk....|..kyksk.....|..kkyyk.....|.kNnkkyk....|knnk..kk....|kkk........."],
  ["#203a5c", "............|...kkkkkk...|..kwbbbbbk..|.kwwbbbbBBk.|kwwbbbbbBBBk|kbbbbbbbBBBk|.kbbbbbBBBk.|..kbbbbBBk..|...kbbBBk...|....kbBk....|.....kk.....|............"],
  ["#4a3266", "....kkkk....|....knnk....|.....kk.....|....kssk....|....ksgk....|...ksggGk...|..kswggGGk..|.ksgwgggGGk.|.kggggggGGk.|.kgggggGGGk.|..kGGGGGGk..|...kkkkkk..."],
  ["#6b4a22", "............|...kkkkkk...|..kwwwwwwk..|.kwwwwwwwsk.|.kwkkwwkksk.|.kwkkwwkksk.|.kwwwkkwwsk.|..kwwwwwsk..|...kwkwsk...|...kwkwsk...|....kkkk....|............"],
  ["#1f4d4f", "............|............|.k...kk...k.|kyk.kyyk.kyk|kyyykyykyyYk|kyyyyyyyyyYk|kyyryybyyrYk|.kyyyyyyyYk.|.kyyyyyyyYk.|.kYYYYYYYYk.|..kkkkkkkk..|............"],
  ["#2d5a36", "............|...kkkkkk...|..krrrwwrk..|.krwwrwwrrk.|.krwwrrrrRk.|krrrrrwwrrRk|krwrrrwwrRRk|.kkkkkkkkkk.|...kwwwwk...|...kwkwkk...|...kwwwsk...|....kkkk...."],
];
const BADGES = ICONS.map(([ground, rows]) => {
  const canvas = document.createElement("canvas");
  canvas.width = canvas.height = 16;
  const paint = canvas.getContext("2d");
  paint.fillStyle = ground;
  paint.fillRect(0, 0, 16, 16);
  rows.split("|").forEach((row, y) => [...row].forEach((key, x) => {
    if (key === ".") return;
    paint.fillStyle = PALETTE[key] ?? PALETTE.n;
    paint.fillRect(x + 2, y + 2, 1, 1);
  }));
  return canvas.toDataURL();
});
