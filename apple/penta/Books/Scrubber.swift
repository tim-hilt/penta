import SwiftUI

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

    @ObservationIgnored private let handle: ReaderHandle
    @ObservationIgnored private let linger: Duration
    @ObservationIgnored private var hideAt = ContinuousClock.now
    @ObservationIgnored private var hiding: Task<Void, Never>?
    @ObservationIgnored private var isHovered = false
    /// Where the thumb was when grabbed.
    @ObservationIgnored private var grabbedAt = 0.0
    /// Whether the drag has started a Scrub yet.
    @ObservationIgnored private var hasScrubbed = false

    init(handle: ReaderHandle, linger: Duration = .seconds(1.5)) {
        self.handle = handle
        self.linger = linger
    }

    /// The viewport moved, by any means: the thumb follows, unless it is dragged.
    func viewportMoved() {
        if isDragging {
            set(\.label, to: handle.view?.scrubLabel)
        } else if let moved = handle.view?.scrubFraction {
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
        label = handle.view?.scrubLabel
        show()
    }

    /// The grabbed thumb was dragged by `distance`, as a fraction of the track:
    /// the viewport follows.
    func drag(by distance: Double) {
        guard isDragging, let view = handle.view else { return }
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
        if hasScrubbed { handle.view?.endScrub() }
        isDragging = false
        label = nil
        if let settled = handle.view?.scrubFraction { set(\.fraction, to: settled) }
        show()
    }

    /// The track was tapped at `fraction`: Scrubs there, as one Jump.
    func jump(to fraction: Double) {
        guard let view = handle.view else { return }
        self.fraction = min(max(fraction, 0), 1)
        view.beginScrub()
        view.scrub(to: self.fraction)
        view.endScrub()
        show()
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
/// Dragging the thumb Scrubs, naming the place in a bubble beside it; tapping
/// the track Scrubs to there. Even faded, the thumb can be grabbed where it is.
struct ScrubberView: View {
    let scrubber: Scrubber

    private let thumbHeight: CGFloat = 44
    /// The width that takes touches and clicks.
    private let hitWidth: CGFloat = 28

    var body: some View {
        GeometryReader { track in
            let travel = max(track.size.height - thumbHeight, 1)
            ZStack(alignment: .topTrailing) {
                Color.clear
                    .contentShape(.rect)
                    .frame(width: hitWidth)
                    .gesture(
                        SpatialTapGesture().onEnded { tap in
                            scrubber.jump(to: (tap.location.y - thumbHeight / 2) / travel)
                        }
                    )
                    .onHover { scrubber.hovered($0) }
                    .allowsHitTesting(scrubber.isShowing)
                    .frame(maxWidth: .infinity, alignment: .trailing)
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
                        case .increment: scrubber.jump(to: scrubber.fraction + 0.1)
                        case .decrement: scrubber.jump(to: scrubber.fraction - 0.1)
                        @unknown default: break
                        }
                    }
            }
        }
        .frame(maxWidth: .infinity)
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
