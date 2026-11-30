# Changelog

All notable changes to `spatie-calendar-links` will be documented in this file.

## 1.0.1 - 2026-11-30

- Upgrade to jiff 1.0. Event constructors and getters now use `jiff::ZonedDateTime` instead of `jiff::Zoned`. All re-exported jiff types, including timestamps, dates and timezones, now come from jiff 1.0.
- Update the remaining dependencies to their latest stable versions.

## 1.0.0 - 2026-11-24

- Generate Google, Yahoo, Outlook and Office 365 calendar links, ICS files and data URIs.
- Support all-day events, guests, separate endpoint timezones, recurring events and reminders.
- Customize URL parameters, ICS properties and generators.
