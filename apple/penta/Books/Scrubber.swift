import SwiftUI

/// What the Scrubber needs of the view it Scrubs: a Book view, or the Article Reader's text.
@MainActor
protocol Scrubbable: AnyObject {
    /// How far down the content the viewport is, from 0 at the start to 1 at the
    /// end; nil until known.
    var scrubFraction: Double? { get }
    /// What the Scrubber shows for where the viewport is; nil until known.
    var scrubLabel: PlaceName? { get }
    /// Scrub: moves the viewport to `fraction` of the way down. The scrubs between
    /// `beginScrub()` and `endScrub()` are one Jump, from where the first started.
    func beginScrub()
    func scrub(to fraction: Double)
    func endScrub()
}

/// The Scrubber's state: where its thumb is, whether it shows, and the place it
/// names while dragged. It shows while the viewport moves, while hovered and while
/// dragged, and fades `linger` after the last of these. Dragging it Scrubs the
/// Reader's book view; the scrubs of one drag are one Jump.
@MainActor @Observable
final class Scrubber {
    /// Where the thumb is, from 0 at the top to 1 at the bottom.
    private(set) var fraction = 0.0
    private(set) var isShowing = false
    /// The place the viewport is at, while dragging; nil otherwise.
    private(set) var label: PlaceName?
    private(set) var isDragging = false

    @ObservationIgnored private let source: () -> (any Scrubbable)?
    @ObservationIgnored private let linger: Duration
    @ObservationIgnored private var hideAt = ContinuousClock.now
    @ObservationIgnored private var hiding: Task<Void, Never>?
    @ObservationIgnored private var isHovered = false
    /// Where the thumb was when grabbed.
    @ObservationIgnored private var grabbedAt = 0.0
    /// Whether the drag has started a Scrub yet.
    @ObservationIgnored private var hasScrubbed = false

    /// Scrubs what `source` returns; nothing while it returns nil.
    init(of source: @escaping () -> (any Scrubbable)?, linger: Duration = .seconds(1.5)) {
        self.source = source
        self.linger = linger
    }

    convenience init(handle: ReaderHandle, linger: Duration = .seconds(1.5)) {
        self.init(of: { [weak handle] in handle?.view }, linger: linger)
    }

    /// The viewport moved, by any means: the thumb follows, unless it is dragged.
    func viewportMoved() {
        if isDragging {
            set(\.label, to: source()?.scrubLabel)
        } else if let moved = source()?.scrubFraction {
            set(\.fraction, to: moved)
        }
        show()
    }

    /// The pointer entered (true) or left the Scrubber (macOS).
    func hovered(_ isHovered: Bool) {
        self.isHovered = isHovered
        show()
    }

    /// The thumb was grabbed: it names the place until released.
    func grab() {
        isDragging = true
        hasScrubbed = false
        grabbedAt = fraction
        label = source()?.scrubLabel
        show()
    }

    /// The grabbed thumb was dragged by `distance`, as a fraction of the track:
    /// the viewport follows.
    func drag(by distance: Double) {
        guard isDragging, let view = source() else { return }
        if !hasScrubbed {
            hasScrubbed = true
            view.beginScrub()
        }
        fraction = min(max(grabbedAt + distance, 0), 1)
        view.scrub(to: fraction)
        set(\.label, to: view.scrubLabel)
    }

    /// The thumb was let go.
    func release() {
        guard isDragging else { return }
        if hasScrubbed { source()?.endScrub() }
        isDragging = false
        label = nil
        if let settled = source()?.scrubFraction { set(\.fraction, to: settled) }
        show()
    }

    /// Moves the thumb by `distance` in one go, for accessibility: one Jump.
    func step(by distance: Double) {
        grab()
        drag(by: distance)
        release()
    }

    /// Shows, and hides once `linger` has passed without anything showing it.
    private func show() {
        set(\.isShowing, to: true)
        hideAt = .now + linger
        guard hiding == nil else { return }
        hiding = Task { [weak self] in
            while let wait = self?.timeToHide {
                try? await Task.sleep(for: wait)
            }
            self?.hiding = nil
            self?.isShowing = false
        }
    }

    /// How long until it may hide; nil once it should.
    private var timeToHide: Duration? {
        if isDragging || isHovered { return linger }
        let left = hideAt - .now
        return left > .zero ? left : nil
    }

    /// Sets `property` only if it changes, so the Scrubber redraws only then.
    private func set<Value: Equatable>(_ property: ReferenceWritableKeyPath<Scrubber, Value>, to value: Value) {
        if self[keyPath: property] != value { self[keyPath: property] = value }
    }
}

/// A thumb on the trailing edge for Scrubbing through the Book, over the pages.
/// It fades in while the pages move or the pointer is over it, and out after.
/// Dragging the thumb Scrubs, naming the place in a bubble beside it. Even faded,
/// it can be grabbed where it is. The track takes no clicks, so nothing jumps.
struct ScrubberView: View {
    let scrubber: Scrubber

    private let thumbHeight: CGFloat = 44
    /// The width that takes touches and clicks.
    private let hitWidth: CGFloat = 28

    var body: some View {
        GeometryReader { track in
            let travel = max(track.size.height - thumbHeight, 1)
            thumb
                .offset(y: scrubber.fraction * travel)
                .onHover { scrubber.hovered($0) }
                .gesture(
                    // Global: the thumb moves under the finger.
                    DragGesture(minimumDistance: 0, coordinateSpace: .global)
                        .onChanged { drag in
                            if !scrubber.isDragging { scrubber.grab() }
                            // A press that hasn't moved yet isn't a Scrub.
                            guard abs(drag.translation.height) >= 3 else { return }
                            scrubber.drag(by: drag.translation.height / travel)
                        }
                        .onEnded { _ in scrubber.release() }
                )
                .accessibilityElement()
                .accessibilityLabel("Scrubber")
                .accessibilityValue(scrubber.fraction.formatted(.percent.precision(.fractionLength(0))))
                .accessibilityIdentifier("scrubber")
                .accessibilityAdjustableAction { direction in
                    switch direction {
                    case .increment: scrubber.step(by: 0.1)
                    case .decrement: scrubber.step(by: -0.1)
                    @unknown default: break
                    }
                }
                // `GeometryReader` alone would place it on the leading edge.
                .frame(maxWidth: .infinity, alignment: .trailing)
        }
        .padding(.vertical, 8)
        .animation(.easeOut(duration: 0.25), value: scrubber.isShowing)
    }

    private var thumb: some View {
        HStack(spacing: 8) {
            if let label = scrubber.label {
                Text(label.name)
                    .font(.subheadline.weight(.medium).monospacedDigit())
                    .lineLimit(1)
                    .padding(.horizontal, 12)
                    .padding(.vertical, 6)
                    .background(.regularMaterial, in: .capsule)
                    .transition(.opacity)
            }
            Capsule()
                .fill(.gray.opacity(scrubber.isDragging ? 0.9 : 0.6))
                .frame(width: scrubber.isDragging ? 8 : 5, height: thumbHeight)
                // Faded, not gone: the thumb still takes a grab.
                .opacity(scrubber.isShowing ? 1 : 0)
                .frame(width: hitWidth, height: thumbHeight)
                .contentShape(.rect)
        }
        .animation(.easeOut(duration: 0.15), value: scrubber.isDragging)
    }
}
