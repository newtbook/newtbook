# Spec Delta

## Purpose

Enables plugin extensions to contribute custom UI widgets and codeblock renderers to the live preview editor.

## ADDED Requirements

### Requirement: YouTube embed player with privacy-enhanced and related-video parameters
The system SHALL embed YouTube videos using an interactive iframe pointing to youtube-nocookie.com by default with rel=0 to restrict recommendations to the current channel.

#### Scenario: Viewing a YouTube codeblock
- **WHEN** a note containing a `youtube` codeblock is rendered in live preview
- **THEN** the system renders an interactive `iframe` player utilizing the privacy-enhanced domain with `rel=0` and `playsinline=1`

### Requirement: Configurable YouTube plugin settings
The system SHALL expose configurable settings for privacy-enhanced mode, related video restrictions, player controls, autoplay, and player width in global and notebook settings.

#### Scenario: Customizing YouTube plugin settings
- **WHEN** a user modifies YouTube embed settings in the Settings Modal
- **THEN** existing and new YouTube embeds update their player dimensions and parameters accordingly

### Requirement: Video start offset parameter support
The system SHALL support start timestamp offsets specified in the codeblock input and pass them to the YouTube player via the start parameter.

#### Scenario: Video start offset
- **WHEN** a `youtube` codeblock includes a start time (e.g. `?t=90` or `?start=90`)
- **THEN** the embedded iframe player starts playback at the specified second offset
