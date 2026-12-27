// Share the result without the answers or any query parameters from the visitor.
export function completion (spanish) {
  const url = 'https://dattadhebe.github.io/reldoc/challenge/' + (spanish ? '?lang=es' : '')
  const title = spanish ? 'Reto de lanzamiento' : 'Release challenge'
  const result = spanish ? '3 de 3 resueltos' : '3 of 3 solved'
  const invitation = spanish
    ? 'He resuelto los 3 pasos del reto de Android de RelDoc. ¿Puedes detectar el fallo antes de publicar?'
    : 'I solved all 3 steps of the RelDoc Android challenge. Can you catch the bug before release?'
  return { url, title, result, message: invitation + '\n' + url }
}

// Draw at social preview size. All graphics are local, so exporting needs no network.
export function drawCard (ctx, card) {
  const ink = '#32112e', lime = '#d5fb63', pink = '#ff8db7'
  const box = (x, y, w, h, radius, color, border = 0) => {
    ctx.beginPath()
    ctx.roundRect(x, y, w, h, radius)
    ctx.fillStyle = color
    ctx.fill()
    if (border) {
      ctx.lineWidth = border
      ctx.stroke()
    }
  }
  const print = (value, x, y, size, width) => {
    ctx.fillStyle = ink
    ctx.font = '700 ' + size + 'px DM, Arial, sans-serif'
    ctx.fillText(value, x, y, width)
  }
  const spark = (x, y, r) => {
    ctx.beginPath()
    ctx.moveTo(x, y - r)
    for (const [dx, dy] of [[r, 0], [0, r], [-r, 0], [0, -r]]) {
      ctx.quadraticCurveTo(x, y, x + dx, y + dy)
    }
    ctx.fillStyle = ink
    ctx.fill()
  }

  ctx.save()
  ctx.strokeStyle = ink
  ctx.lineCap = ctx.lineJoin = 'round'
  box(0, 0, 1200, 630, 0, '#fffbf6')
  box(20, 20, 1160, 590, 36, '#ffe1ed', 6)
  box(20, 20, 1160, 478, 36, '#fffbf6', 6)
  print('RelDoc', 78, 121, 62, 235)
  box(320, 69, 194, 61, 31, lime, 4)
  print('ANDROID', 349, 110, 29, 135)
  print(card.title, 78, 237, 58, 640)
  print('3/3', 70, 435, 215, 440)

  // A stack of release builds behind a checked phone.
  ctx.save()
  ctx.translate(920, 254)
  ctx.rotate(-0.54)
  for (const color of ['#d4c0ff', pink, lime]) {
    ctx.rotate(0.25)
    ctx.translate(34, 0)
    box(-203, -119, 210, 296, 28, color, 7)
  }
  box(-135, -100, 74, 10, 5, ink)
  box(-163, -39, 130, 130, 65, ink)
  ctx.beginPath()
  ctx.moveTo(-128, 24)
  ctx.lineTo(-104, 47)
  ctx.lineTo(-66, 3)
  ctx.lineWidth = 15
  ctx.strokeStyle = lime
  ctx.stroke()
  ctx.restore()
  spark(701, 108, 32)
  spark(1075, 337, 41)
  spark(1026, 395, 15)
  print(card.url.replace('https://', ''), 78, 570, 36, 1040)
  ctx.restore()
}
