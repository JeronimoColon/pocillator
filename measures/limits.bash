# SPDX-License-Identifier: MIT OR Apache-2.0
# shellcheck shell=bash
# The limits on the numbers. ./check and ./measure both read them from the one place they're written
# down: the table in docs/measures.md. Both scripts have a function called `fail`, and both run in
# the repository's folder.

limits_file=docs/measures.md

# What find_limit found: whether it's a limit over or under, its number, its unit, and what a
# number past it does (fails or warns).
limit_side="" limit_number="" limit_unit="" limit_effect=""

# Finds the limit on the number with this name.
find_limit() {
  local wanted="$1" name limit effect
  while IFS='|' read -r _ name limit effect _; do
    read -r name <<<"$name"
    if [[ $name == "$wanted" ]]; then
      read -r limit_side limit_number limit_unit <<<"$limit"
      read -r limit_effect <<<"$effect"
      check_limit "$wanted"
      return
    fi
  done <"$limits_file"
  fail "$limits_file has no limit for: $wanted"
}

# A limit that isn't written the right way would be no limit at all, so it's checked.
check_limit() {
  local name="$1"
  [[ $limit_side == over || $limit_side == under ]] \
    || fail "the limit on $name should say over or under, but says: $limit_side"
  [[ $limit_number == +([0-9]) ]] || fail "the limit on $name isn't a whole number: $limit_number"
  [[ $limit_effect == fails || $limit_effect == warns ]] \
    || fail "the limit on $name should say fails or warns, but says: $limit_effect"
}

# Whether the number is past the limit that find_limit found.
is_past_limit() {
  local number limit
  number="$(in_hundredths "$1")" || fail "not a number: $1"
  limit="$(in_hundredths "$limit_number")" || fail "not a number: $limit_number"
  if [[ $limit_side == over ]]; then
    ((number > limit))
  else
    ((number < limit))
  fi
}

# Turns a number with at most two decimals into a whole number of hundredths (99.32 becomes 9932).
in_hundredths() {
  local whole decimals
  IFS=. read -r whole decimals <<<"$1"
  [[ $whole == +([0-9]) && $decimals == *([0-9]) ]] || return 1
  decimals="${decimals}00"
  echo "$((10#$whole * 100 + 10#${decimals:0:2}))"
}

# The message for a number that is past the limit that find_limit found.
past_limit_text() {
  local name="$1" number="$2"
  echo "$name: $number $limit_unit, $limit_side the limit of $limit_number $limit_unit"
}
