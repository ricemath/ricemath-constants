# Runs the R examples of r/README.md, in order, in one new environment.
# The install commands are bash blocks and the table has no code block, so only the blocks
# fenced as ```r are run. A page that is missing, or has no R example, fails the test.
root <- normalizePath(Sys.getenv("RICEMATH_ROOT", "../../.."), mustWork = TRUE)
page <- file.path(root, "r", "README.md")

# Return the text of each block fenced as ```r, in the order of the page.
r_blocks <- function(lines) {
  blocks <- list()
  current <- NULL
  info <- ""
  for (ln in lines) {
    if (is.null(current)) {
      if (startsWith(ln, "```")) {
        info <- trimws(substring(ln, 4))
        current <- character(0)
      }
    } else if (identical(ln, "```")) {
      if (identical(info, "r")) blocks[[length(blocks) + 1]] <- current
      current <- NULL
    } else {
      current <- c(current, ln)
    }
  }
  blocks
}

test_that("the R examples of the page run in order in one environment", {
  if (!file.exists(page)) fail(paste("the page is missing:", page))
  blocks <- r_blocks(readLines(page, encoding = "UTF-8"))
  expect_gt(length(blocks), 0)
  env <- new.env(parent = globalenv())
  for (i in seq_along(blocks)) {
    problem <- tryCatch({
      for (e in parse(text = paste(blocks[[i]], collapse = "\n"), keep.source = FALSE)) {
        eval(e, env)
      }
      NULL
    }, error = function(err) conditionMessage(err))
    expect_null(problem, info = paste("R example", i, "of r/README.md"))
  }
})
