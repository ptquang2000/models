// Self-check for lesson pages: each input.q holds its expected number in data-a (data-tol optional).
// Entries are kept in localStorage under <body data-key> plus the box's data-id. A box with no
// data-id uses its position among the boxes with no data-id, so keep those in order.
(function () {
  var boxes = Array.prototype.slice.call(document.querySelectorAll('input.q'));
  var score = document.getElementById('score');
  var KEY = document.body.dataset.key;
  function parse(text) {
    text = text.trim().replace(',', '.').replace('−', '-');
    if (text === '') return null;
    var parts = text.split('/');
    var value = parts.length === 2 ? Number(parts[0]) / Number(parts[1]) : Number(text);
    return isFinite(value) ? value : NaN;
  }
  function check(box) {
    var value = parse(box.value);
    var tol = Number(box.dataset.tol || 0.006);
    box.classList.remove('ok', 'no');
    if (value === null) return;
    box.classList.add(Math.abs(value - Number(box.dataset.a)) <= tol ? 'ok' : 'no');
  }
  function total() {
    var right = boxes.filter(function (b) { return b.classList.contains('ok'); }).length;
    score.textContent = right + ' / ' + boxes.length + ' checked';
  }
  var position = 0;
  boxes.forEach(function (box) {
    var slot = KEY + (box.dataset.id || position++);
    box.setAttribute('inputmode', 'decimal');
    box.setAttribute('autocomplete', 'off');
    try { box.value = localStorage.getItem(slot) || ''; } catch (e) {}
    check(box);
    box.addEventListener('input', function () {
      try { localStorage.setItem(slot, box.value); } catch (e) {}
      check(box); total();
    });
  });
  total();
})();
