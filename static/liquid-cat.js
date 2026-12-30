// The liquid cat on the home page: a pixel-art cat that sits for a while,
// melts into a puddle, flows somewhere else and pulls itself back together.
// (Cats really do behave a bit like liquids: see the 2017 Ig Nobel Prize in
// Physics.)
//
// The head always stays whole, so you can still tell it's the cat.
// Only the body melts: it gets lower and wider, and the head sinks onto it.

const canvas = document.querySelector('#liquid-cat');

if (canvas) {
  const context = canvas.getContext('2d');
  const width = canvas.width;
  const height = canvas.height;

  // The cat, one character per pixel:
  // # = fur, e = eye, n = nose, m = mouth, . = nothing.
  // Rows 0 to 7 are the head, rows 8 to 12 the body (with the tail).
  const sprite = [
    '...#.....#........',
    '...##...##........',
    '..#########.......',
    '.###e###e###......',
    '.#####n#####......',
    '.####m#m####......',
    '..#########.......',
    '...#######........',
    '..#########....#..',
    '.###########...#..',
    '#############..#..',
    '################..',
    '##############....',
  ];
  const catWidth = sprite[0].length;
  const catHeight = sprite.length;
  const headRows = 8;
  // The row with the nose: in puddle form, the head sinks in up to just below it.
  const noseRow = sprite.findIndex((row) => row.includes('n'));
  const bodyHeight = catHeight - headRows;
  const bodyMiddle = 8.5;  // the column the body melts around

  // How the cat looks right now. `melted` goes from 0 (sitting) to 1 (puddle).
  let left = Math.floor((width - catWidth) / 2);
  let melted = 0;
  let time = 0;
  let blinking = false;

  // How tall the body is at screen column x, as a share of its full height.
  // A melted body is lower at the edges, like a drop, with small waves on top.
  function bodyScale(x) {
    const distance =
        Math.min(Math.abs(x - (left + bodyMiddle)) / (catWidth * 0.9), 1);
    const drop = 1 - 0.45 * melted - 0.3 * melted * distance * distance;
    const waves = 1 + 0.08 * melted * Math.sin(0.6 * x - 0.3 * time);
    return drop * waves;
  }

  function draw() {
    const style = getComputedStyle(document.documentElement);
    const fur = style.getPropertyValue('--text');
    const face = style.getPropertyValue('--panel-background');
    context.clearRect(0, 0, width, height);

    // The body: for each pixel of the canvas, look up which pixel of the
    // sprite lands there after squashing and stretching. Going this way round
    // (screen to sprite) leaves no holes in the puddle.
    const stretch = 1 + 0.6 * melted;
    context.fillStyle = fur;
    for (let x = 0; x < width; x++) {
      const column =
          Math.floor(bodyMiddle + (x + 0.5 - (left + bodyMiddle)) / stretch);
      if (column < 0 || column >= catWidth) {
        continue;
      }
      const scale = bodyScale(x + 0.5);
      for (let y = height - 1; y >= 0; y--) {
        const row = Math.floor(catHeight - (height - y - 0.5) / scale);
        if (row < headRows) {
          break;  // above the body
        }
        if (sprite[row][column] !== '.') {
          context.fillRect(x, y, 1, 1);
        }
      }
    }

    // The head, unchanged, resting on top of the body. The more the cat
    // is melted, the deeper the head sinks into the puddle: fully melted,
    // only the ears, eyes and nose are above the surface.
    const surface = Math.round(height - bodyHeight * bodyScale(left + 6.5));
    const sink = Math.round(melted * (headRows - noseRow - 1));
    const top = surface - headRows + sink;
    const headLeft = Math.round(left);
    for (let row = 0; row < headRows; row++) {
      for (let column = 0; column < catWidth; column++) {
        const pixel = sprite[row][column];
        if (pixel === '.') {
          continue;
        }
        // Below the surface, the face is under the puddle: only fur shows.
        const underwater = top + row >= surface;
        const isFace = !underwater &&
            (pixel === 'n' || pixel === 'm' || (pixel === 'e' && !blinking));
        context.fillStyle = isFace ? face : fur;
        context.fillRect(headLeft + column, top + row, 1, 1);
      }
    }
  }

  // Smooth start and stop for melting and reforming.
  function ease(progress) {
    return progress * progress * (3 - 2 * progress);
  }

  // The cat goes through four phases, again and again.
  let phase = 'sit';
  let tick = 0;
  let target = left;

  function step() {
    time += 1;
    tick += 1;
    blinking = time % 80 < 3;  // blink every 4 seconds

    if (phase === 'sit' && tick >= 90) {
      phase = 'melt';
      tick = 0;
    } else if (phase === 'melt') {
      melted = ease(Math.min(tick / 40, 1));
      if (tick >= 40) {
        // Pick a new spot, far enough away to be worth the trip.
        do {
          target = Math.floor(Math.random() * (width - catWidth * 1.8));
        } while (Math.abs(target - left) < 20);
        phase = 'flow';
        tick = 0;
      }
    } else if (phase === 'flow') {
      // A quarter pixel per step: slow and smooth.
      left += Math.sign(target - left) * 0.25;
      if (Math.abs(target - left) < 0.25) {
        left = target;
        phase = 'reform';
        tick = 0;
      }
    } else if (phase === 'reform') {
      melted = 1 - ease(Math.min(tick / 40, 1));
      if (tick >= 40) {
        phase = 'sit';
        tick = 0;
      }
    }
    draw();
  }

  // Draw the sitting cat right away. People who ask their system for
  // less motion get a cat that just sits; everyone else gets the show.
  draw();
  if (!window.matchMedia('(prefers-reduced-motion: reduce)').matches) {
    // 20 steps per second.
    setInterval(step, 50);
  }
}
