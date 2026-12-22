// Checkboxes that remember: the progress page, and a box on every exercise in a chapter.
// State lives in this browser's localStorage, so it needs no network.
(function () {
  var KEY = "sleigh-book-progress";
  var state = {};
  try { state = JSON.parse(localStorage.getItem(KEY) || "{}"); } catch (e) {}
  function save() { try { localStorage.setItem(KEY, JSON.stringify(state)); } catch (e) {} }

  function wire(box) {
    box.checked = !!state[box.dataset.key];
    box.addEventListener("change", function () {
      if (box.checked) state[box.dataset.key] = 1; else delete state[box.dataset.key];
      save();
      tally();
    });
  }

  // in a chapter: a box before each numbered exercise, and one for the reading itself
  var m = location.pathname.match(/\/(\d\d)-[^/]*\.html$/);
  if (m && m[1] !== "00") {
    var ch = "ch" + m[1];
    var h = document.getElementById("exercises");
    if (h) {
      var list = h.nextElementSibling;
      while (list && list.tagName !== "OL") list = list.nextElementSibling;
      if (list) {
        Array.prototype.forEach.call(list.children, function (li, i) {
          var box = document.createElement("input");
          box.type = "checkbox";
          box.dataset.key = ch + ":ex:" + (i + 1);
          box.className = "exercise-box";
          box.title = "Done";
          li.insertBefore(box, li.firstChild);
        });
      }
    }
    var main = document.querySelector("main");
    if (main) {
      var p = document.createElement("p");
      p.className = "chapter-done";
      p.innerHTML = '<label><input type="checkbox" data-key="' + ch + ':read"> I have read this chapter</label>' +
        ' &middot; <a href="progress.html">Your progress</a>';
      main.appendChild(p);
    }
  }

  function tally() {
    var all = document.querySelectorAll(".progress-list input[data-key]");
    if (!all.length) return;
    var done = 0;
    Array.prototype.forEach.call(all, function (b) { if (b.checked) done++; });
    var total = document.getElementById("progress-total");
    if (total) {
      var pct = Math.round((100 * done) / all.length);
      total.innerHTML = "<strong>" + done + " of " + all.length + "</strong> done (" + pct + "%)" +
        '<span class="progress-bar"><span style="width:' + pct + '%"></span></span>';
    }
    function count(prefix) {
      var n = 0, d = 0;
      Array.prototype.forEach.call(all, function (b) {
        if (b.dataset.key.indexOf(prefix) === 0) { n++; if (b.checked) d++; }
      });
      return [d, n];
    }
    Array.prototype.forEach.call(document.querySelectorAll(".progress-count"), function (s) {
      var c = count(s.dataset.chapter + ":");
      s.textContent = c[0] + "/" + c[1];
      s.classList.toggle("complete", c[0] === c[1]);
    });
    Array.prototype.forEach.call(document.querySelectorAll(".milestone"), function (box) {
      var d = 0, n = 0;
      for (var i = +box.dataset.from; i <= +box.dataset.to; i++) {
        var c = count("ch" + (i < 10 ? "0" : "") + i + ":");
        d += c[0]; n += c[1];
      }
      Array.prototype.forEach.call(box.querySelectorAll("input[data-key]"), function (b) { n++; if (b.checked) d++; });
      var reached = d === n;
      box.classList.toggle("reached", reached);
      box.querySelector(".milestone-state").textContent = reached ? "Milestone reached." : (n - d) + " to go.";
    });
  }

  Array.prototype.forEach.call(document.querySelectorAll("input[data-key]"), wire);
  tally();
})();
