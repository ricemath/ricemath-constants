# Replays tests/data (oracle fixtures) and, when RUST_RESULTS is set, the Rust results bit for bit.
root <- normalizePath(Sys.getenv("RICEMATH_ROOT", "../../.."), mustWork = TRUE)

bits <- function(v) paste(rev(as.character(writeBin(v, raw(), endian = "little"))), collapse = "")
tsv <- function(f) read.delim(file.path(root, "tests/data", f), colClasses = "character", quote = "")
ns <- asNamespace("ricemathconstants")

test_that("named functions agree with the oracle fixtures", {
  t <- tsv("named_constants.tsv")
  expect_gte(nrow(t), 20)
  for (i in seq_len(nrow(t))) {
    want <- as.numeric(t$expected[i])
    got <- get(t$function.[i], ns)()
    expect_lte(abs(got - want), 1e-15 * abs(want))
    expect_equal(unname(measured(t$key[i])["std_dev"]), as.numeric(t$uncertainty[i]))
  }
})

test_that("earlier adjustments agree with the oracle fixtures", {
  t <- tsv("earlier_years.tsv")
  expect_gt(nrow(t), 900)
  for (i in seq_len(nrow(t))) {
    want <- as.numeric(t$expected[i])
    year <- as.integer(t$year[i])
    if (t$kind[i] == "value") {
      expect_lte(abs(value_in(t$key[i], year) - want), 1e-15 * abs(want))
    } else {
      from <- as.integer(t$from_year[i])
      got <- change_in_sigma(t$key[i], from, year)
      m <- measured_in(t$key[i], from)
      tol <- 3e-16 * abs(m[["value"]]) / m[["std_dev"]] + 1e-12 * abs(want)
      expect_lte(abs(got - want), tol)
    }
  }
})

test_that("relations fixture keys round trip", {
  for (k in tsv("codata_relations.tsv")$key) expect_equal(key(from_key(k)), k)
})

test_that("results equal the Rust results bit for bit", {
  path <- Sys.getenv("RUST_RESULTS")
  skip_if(path == "", "RUST_RESULTS not set (tools/gate.sh sets it)")
  rows <- strsplit(readLines(path), "\t")
  checks <- 0
  for (r in rows) {
    if (r[1] == "constant") {
      i <- as.integer(r[2])
      m <- measured(i)
      expect_identical(c(bits(m[["value"]]), bits(m[["std_dev"]])), r[4:5])
      expect_identical(bits(relative_uncertainty(i)), r[6])
      expect_identical(is_exact(i), r[7] == "1")
      expect_identical(unit(i), r[8])
      expect_identical(name(i), r[9])
      expect_identical(key(i), r[3])
      expect_identical(find(r[3]), as.numeric(i))
    } else if (r[1] == "year") {
      i <- as.integer(r[2]); y <- as.integer(r[3])
      if (r[4] == "err") {
        expect_error(value_in(i, y), class = "ricemath_error")
      } else {
        m <- measured_in(i, y)
        expect_identical(c(bits(m[["value"]]), bits(m[["std_dev"]])), r[4:5])
        expect_identical(is_exact_in(i, y), r[6] == "1")
      }
    } else if (r[1] == "sigma") {
      args <- as.integer(r[2:4])
      if (r[5] == "err") {
        expect_error(change_in_sigma(args[1], args[2], args[3]), class = "ricemath_error")
      } else {
        expect_identical(bits(change_in_sigma(args[1], args[2], args[3])), r[5])
      }
    } else if (r[1] == "named") {
      expect_identical(bits(get(r[2], ns)()), r[3])
      m <- get(paste0(r[2], "_u"), ns)()
      expect_identical(c(bits(m[["value"]]), bits(m[["std_dev"]])), r[3:4])
    } else if (r[1] == "year_main") {
      expect_equal(codata_year(), as.numeric(r[2]))
    } else if (r[1] == "years") {
      expect_equal(years(), as.numeric(strsplit(gsub("[][ ]", "", r[2]), ",")[[1]]))
    } else {
      next
    }
    checks <- checks + 1
  }
  expect_gt(checks, 1000)
})

test_that("rejected input gives an error and R goes on", {
  err <- function(expr, arg) {
    e <- tryCatch(expr, ricemath_error = function(e) e)
    expect_s3_class(e, "ricemath_error")
    expect_identical(e$argument, arg)
    expect_true(nzchar(e$reason))
    expect_true(e$kind %in% c("invalid_input", "length", "overflow", "null_pointer", "internal"))
  }
  err(value(100000), "c")
  err(value(-1), "c")
  err(value(1.5), "c")
  err(value(2^40), "c")
  err(value(NA_real_), "c")
  err(value(c(1, 2)), "c")
  err(value_in(0, 2018), "year")
  err(value_in(0, 70000), "year")
  err(change_in_sigma("planck", 2022, 2014), "from_year")
  err(change_in_sigma("planck", 2014, 2018), "to_year")
  err(find("no such constant"), "text")
  err(find(NA_character_), "text")
  err(from_key("Planck"), "text")
  err(find(strrep("x", 300)), "text")
  for (n in 0:500) expect_error(find("nope"), class = "ricemath_error")
  expect_equal(value("speed_of_light"), 299792458)
})

test_that("lists and lookups", {
  all <- list_constants()
  expect_gt(length(all), 50)
  expect_equal(name("speed_of_light"), "speed of light in vacuum")
  expect_equal(unit("speed_of_light"), "m s-1")
  expect_true(is_exact("boltzmann_constant"))
  expect_equal(length(search("")), length(all))
  expect_true(all(c(2014, 2022) %in% years()))
  expect_equal(codata_year(), 2022)
})
