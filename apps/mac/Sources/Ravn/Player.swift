// Playing the recording: from any moment, at any speed, with the voices at their own pitch.
import AVFoundation

@MainActor final class Player: NSObject, ObservableObject {
    @Published private(set) var playing = false
    @Published private(set) var time = 0.0
    @Published private(set) var speed = 1.0
    /// The length of the recording, once it is known.
    @Published private(set) var length = 0.0
    /// Called when this Mac cannot play the recording, and when it has been played to its end.
    var cannot: () -> Void = {}
    var over: () -> Void = {}
    private let player = AVPlayer()
    private var ready = false
    /// Where a seek under way is going.  Until it is there, that is where we are.
    private var target: Double?
    private var seeks = 0
    private var watch: NSKeyValueObservation?
    /// How large the picture is, when there is one that can be shown, and who is told once that is known.
    private(set) var picture = CGSize.zero
    var pictured: () -> Void = {}

    func open(_ path: String, at: Double) {
        close()
        // Without this, a place in an MP3 is a guess that is further off the longer the recording is.
        let asset = AVURLAsset(url: URL(fileURLWithPath: path), options: [AVURLAssetPreferPreciseDurationAndTimingKey: true])
        let item = AVPlayerItem(asset: asset)
        item.audioTimePitchAlgorithm = .timeDomain
        player.automaticallyWaitsToMinimizeStalling = false
        target = at
        time = at
        watch = item.observe(\.status, options: [.initial, .new]) { [weak self] item, _ in
            DispatchQueue.main.async { self?.look(at: item) }
        }
        NotificationCenter.default.addObserver(self, selector: #selector(ended(_:)), name: .AVPlayerItemDidPlayToEndTime, object: item)
        player.replaceCurrentItem(with: item)
    }

    private func look(at item: AVPlayerItem) {
        guard item === player.currentItem else { return }
        if item.status == .failed { pause(); cannot(); return }
        guard item.status == .readyToPlay, !ready else { return }
        ready = true
        if item.duration.seconds.isFinite { length = item.duration.seconds }
        if let film = item.tracks.compactMap({ $0.assetTrack }).first(where: { $0.mediaType == .video }), film.isDecodable {
            let size = film.naturalSize.applying(film.preferredTransform)
            picture = CGSize(width: abs(size.width), height: abs(size.height))
        }
        // Not decoded before somebody asks to see it.
        show(on: nil)
        if let target { seek(target) }
        if playing { player.rate = Float(speed) }
        pictured()
    }
    /// Show the picture here, or nowhere: then it is not decoded either.
    func show(on layer: AVPlayerLayer?) {
        layer?.player = player
        for track in player.currentItem?.tracks ?? [] where track.assetTrack?.mediaType == .video { track.isEnabled = layer != nil }
    }

    /// Where the sound is now.
    var now: Double {
        if let target { return target }
        let at = player.currentTime().seconds
        return at.isFinite ? max(0, at) : 0
    }
    /// What is read as a time changes once a second; the waves are drawn from `now`.
    func tick() { let now = self.now; if clock(now) != clock(time) { time = now } }

    func seek(_ to: Double) {
        let to = max(0, length > 0 ? min(to, length) : to)
        target = to
        time = to
        guard ready else { return }
        seeks += 1
        let mine = seeks
        player.seek(to: CMTime(seconds: to, preferredTimescale: 48000), toleranceBefore: .zero, toleranceAfter: .zero) { [weak self] _ in
            DispatchQueue.main.async { if let self, self.seeks == mine { self.target = nil } }
        }
    }
    func play() {
        guard player.currentItem != nil else { return }
        playing = true
        if ready { player.rate = Float(speed) }
    }
    func pause() { playing = false; player.pause(); tick() }
    func set(speed new: Double) {
        speed = min(max(new, 0.5), 2)
        if playing && ready { player.rate = Float(speed) }
    }
    func close() {
        pause()
        NotificationCenter.default.removeObserver(self, name: .AVPlayerItemDidPlayToEndTime, object: nil)
        watch = nil
        player.replaceCurrentItem(with: nil)
        ready = false
        target = nil
        length = 0
        picture = .zero
        seeks += 1
    }

    /// It may be told on another thread.
    @objc nonisolated private func ended(_ note: Notification) { DispatchQueue.main.async { self.pause(); self.over() } }
}
