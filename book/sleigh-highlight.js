// Teach the bundled highlight.js about Sleigh, then redo the blocks it could not colour.
(function () {
  if (typeof hljs === "undefined") return;
  hljs.registerLanguage("sleigh", function (hljs) {
    return {
      keywords: {
        keyword: "fn memo type test match case if else for in var while break continue return",
        literal: "true false it",
        built_in:
          "words lines paragraphs ints chars split trim join str int len sum product count map filter fold " +
          "reduce any all min max sort sortBy reverse first last take drop find nth iterate list set keys " +
          "values replace base abs gcd lcm print trace zip enumerate flatten range stdin read env arg example " +
          "num den floor ceil round get counts windows chunks transpose combinations permutations minBy maxBy " +
          "groupBy sign pow sqrt digits startsWith endsWith indexOf unique takeWhile dropWhile slice repeat " +
          "upper lower isDigit isAlpha isUpper isLower ord chr manhattan heap push pop shift matches md5 merge " +
          "cycle inverse primes isPrime factorize divisors scan flatMap put tuple fail dot graph digraph disjoint unite group groupSize groups pairs sumBy grid dims neighbors4 " +
          "neighbors8 findAll locate showGrid turnLeft turnRight bfs bfsFrom path floodfill components dfs " +
          "toposort dijkstra cheapestPath astar bisect crt",
      },
      contains: [
        hljs.COMMENT("#(?!\\[)", "$"),
        hljs.QUOTE_STRING_MODE,
        { className: "string", begin: /'(\\.|[^'\\])'/ },
        { className: "number", begin: /\b\d[\d_]*(e\d+)?\b/ },
        { className: "type", begin: /\b[A-Z]\w*/ },
      ],
    };
  });
  document.querySelectorAll("code.language-sleigh").forEach(function (block) {
    block.textContent = block.textContent;
    block.classList.remove("hljs");
    hljs.highlightBlock(block);
  });
})();
