const SOUND = {
  steps: [0, 2, 4, 5, 7],
  cues({ enter, burst, launch, plus, roll, done, set, full }, a, up) {
    const list = [[enter, "clack", .4, 0, 1], [enter + .16, "knock", .4, -3, 1]];
    if (a.tier === 2) [.62, .48, .35, .23, .12].forEach((before, i) => list.push([burst - before, "knock", .3 + i * .08, i]));
    list.push([burst, "knock", .7, -5], [burst, "drum", .5 + a.tier * .2, 4], [burst, "chime", .75, up], [burst, "bell", .3 + a.tier * .25, up - 3]);
    if (a.tier) list.push([burst + .13, "chime", .7, up], [burst + .26, "chime", .7, up + 5]);
    list.push([launch, "block", .4, 5, 1], [plus, "knock", .8, -3], [plus, "drum", .5, 6]);
    list.push(...ticks(plus, roll, a.points, "click", .6, 3));
    const rings = a.points / 5;
    for (let i = 0; i < rings; i++) list.push([plus + roll * i / rings, "chime", .4, up - 5]);
    list.push([done, "bell", .6, up], [done, "knock", .6], [set, "block", .5, 0, 1]);
    if (a.complete) {
      for (let i = 0; i < 12; i++) list.push([full + i * .075, "bell", .35 + i * .02, 0, .3], [full + i * .075, "click", .5, 0, 1]);
      list.push([full + .95, "clack", 1, -5], [full + .95, "drum", 1], [full + .95, "bell", .8, -5], [full + .95, "chime", .7, -5]);
    }
    return list;
  },
};
