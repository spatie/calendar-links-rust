# Generate add to calendar links for Google, iCal and other calendar systems

[![Latest version on crates.io](https://img.shields.io/crates/v/spatie-calendar-links.svg?style=flat-square)](https://crates.io/crates/spatie-calendar-links)
[![Tests](https://img.shields.io/github/actions/workflow/status/spatie/calendar-links-rust/ci.yml?branch=main&style=flat-square)](https://github.com/spatie/calendar-links-rust/actions/workflows/ci.yml)
[![License](https://img.shields.io/badge/license-MIT-blue.svg?style=flat-square)](https://github.com/spatie/calendar-links-rust/blob/main/LICENSE.md)
[![Total downloads](https://img.shields.io/crates/d/spatie-calendar-links.svg?style=flat-square)](https://crates.io/crates/spatie-calendar-links)

Generate links to add events to Google Calendar, Outlook, Yahoo and other calendar systems.

```rust
use spatie_calendar_links::Link;

let url = Link::create(
    "Birthday party",
    "2027-03-15T10:00[Europe/Brussels]".parse()?,
    "2027-03-15T17:00[Europe/Brussels]".parse()?,
)?.google();
println!("{url}");
# assert_eq!(url, "https://calendar.google.com/calendar/render?action=TEMPLATE&dates=20270315T100000/20270315T170000&ctz=Europe/Brussels&text=Birthday+party");
# Ok::<(), Box<dyn std::error::Error>>(())
```

## Support us

[<img src="https://spatie.be/github-ad-image/calendar-links-rust.jpg" width="419px" />](https://spatie.be/github-ad-click/calendar-links-rust)

We invest a lot of resources into creating [best in class open source packages](https://spatie.be/open-source). You can support us by [buying one of our paid products](https://spatie.be/open-source/support-us).

We highly appreciate you sending us a postcard from your hometown, mentioning which of our package(s) you are using. You'll find our address on [our contact page](https://spatie.be/about-us). We publish all received postcards on [our virtual postcard wall](https://spatie.be/open-source/postcards).

## Documentation

All documentation is available [on our documentation site](https://spatie.be/docs/calendar-links-rust/v1/introduction).

You can install the package with Cargo:

```sh
cargo add spatie-calendar-links
```

## Testing

```sh
cargo test --locked --all-targets --all-features
cargo test --locked --doc --all-features
```

## Changelog

Please see [CHANGELOG](CHANGELOG.md) for more information on what has changed recently.

## Contributing

Please see [CONTRIBUTING](CONTRIBUTING.md) for details.

## Security vulnerabilities

Please review [our security policy](SECURITY.md) on how to report security vulnerabilities.

## Credits

- [Sebastian De Deyne](https://github.com/sebastiandedeyne)
- [Freek Van der Herten](https://github.com/freekmurze)
- [All contributors](https://github.com/spatie/calendar-links-rust/graphs/contributors)

## License

The MIT License (MIT). See [LICENSE.md](https://github.com/spatie/calendar-links-rust/blob/main/LICENSE.md).
