import 'package:flutter/material.dart';

import '../core/context_ext.dart';
import '../core/i18n.dart';
import '../core/theme.dart';
import 'common.dart';

const podcastSpeeds = <double>[
  0.5,
  0.6,
  0.75,
  0.9,
  1.0,
  1.1,
  1.25,
  1.5,
  1.75,
  2.0,
];

int nearestSpeedIndex(double rate) {
  var best = 0;
  var distance = double.infinity;
  for (var i = 0; i < podcastSpeeds.length; i++) {
    final next = (podcastSpeeds[i] - rate).abs();
    if (next < distance) {
      best = i;
      distance = next;
    }
  }
  return best;
}

String formatPodcastSpeed(double rate) {
  final text = rate == rate.roundToDouble() ? rate.toStringAsFixed(1) : '$rate';
  return '$text×';
}

class RehearsePodcastSettingsSheet extends StatelessWidget {
  const RehearsePodcastSettingsSheet({
    super.key,
    required this.rate,
    required this.onRate,
    required this.autoplay,
    required this.onAutoplay,
    required this.pauseEachLine,
    required this.onPauseEachLine,
    required this.loopLine,
    required this.onLoopLine,
    required this.translation,
    required this.onTranslation,
    required this.generating,
    required this.onGenerate,
    required this.onClose,
  });

  final double rate;
  final ValueChanged<double> onRate;
  final bool autoplay;
  final ValueChanged<bool> onAutoplay;
  final bool pauseEachLine;
  final ValueChanged<bool> onPauseEachLine;
  final bool loopLine;
  final ValueChanged<bool> onLoopLine;
  final bool translation;
  final ValueChanged<bool> onTranslation;
  final bool generating;
  final VoidCallback onGenerate;
  final VoidCallback onClose;

  @override
  Widget build(BuildContext context) {
    final c = context.ink;
    final speedIndex = nearestSpeedIndex(rate);
    final speed = podcastSpeeds[speedIndex];
    final autoplayDisabled = pauseEachLine || loopLine;

    Widget divider() => Divider(height: 1, color: c.line);

    Widget speedButton(IconData icon, bool enabled, VoidCallback onTap) {
      return GestureDetector(
        onTap: enabled ? onTap : null,
        child: Opacity(
          opacity: enabled ? 1 : 0.35,
          child: Container(
            width: 32,
            height: 32,
            alignment: Alignment.center,
            decoration: BoxDecoration(
              color: c.card,
              shape: BoxShape.circle,
              border: Border.all(color: c.border),
            ),
            child: Icon(icon, size: 17, color: c.ink),
          ),
        ),
      );
    }

    Widget switchRow({
      required String label,
      required bool value,
      required ValueChanged<bool> onChanged,
      bool disabled = false,
      String? semanticsLabel,
    }) {
      return Opacity(
        opacity: disabled ? 0.45 : 1,
        child: Padding(
          padding: const EdgeInsets.symmetric(vertical: 9),
          child: Row(
            children: [
              Expanded(
                child: Text(
                  label,
                  style: TextStyle(
                    fontSize: 13,
                    fontWeight: FontWeight.w700,
                    color: c.ink,
                  ),
                ),
              ),
              Semantics(
                label: semanticsLabel ?? label,
                child: Switch(
                  value: value,
                  onChanged: disabled ? null : onChanged,
                ),
              ),
            ],
          ),
        ),
      );
    }

    return SafeArea(
      top: false,
      child: Container(
        decoration: BoxDecoration(
          color: c.card,
          borderRadius: const BorderRadius.vertical(
            top: Radius.circular(28),
          ),
        ),
        padding: const EdgeInsets.fromLTRB(20, 8, 20, 22),
        child: Column(
          mainAxisSize: MainAxisSize.min,
          crossAxisAlignment: CrossAxisAlignment.stretch,
          children: [
            Center(
              child: Container(
                width: 44,
                height: 4,
                margin: const EdgeInsets.only(bottom: 10),
                decoration: BoxDecoration(
                  color: c.line,
                  borderRadius: BorderRadius.circular(2),
                ),
              ),
            ),
            Text(
              tr('podcastSettings'),
              style: serifText(
                fontSize: 18,
                fontWeight: FontWeight.w800,
                color: c.ink,
              ),
            ),
            const SizedBox(height: 10),
            Flexible(
              child: SingleChildScrollView(
                child: Column(
                  crossAxisAlignment: CrossAxisAlignment.stretch,
                  children: [
                    Padding(
                      padding: const EdgeInsets.only(bottom: 6, left: 2),
                      child: Text(
                        tr('podcastPlaybackSection'),
                        style: TextStyle(
                          fontSize: 11,
                          fontWeight: FontWeight.w900,
                          letterSpacing: 0.2,
                          color: c.inkMuted,
                        ),
                      ),
                    ),
                    Container(
                      padding: const EdgeInsets.symmetric(horizontal: 12),
                      decoration: BoxDecoration(
                        color: c.cardAlt,
                        borderRadius: BorderRadius.circular(18),
                        border: Border.all(color: c.cardBorder),
                      ),
                      child: Column(
                        children: [
                          Padding(
                            padding: const EdgeInsets.symmetric(vertical: 9),
                            child: Row(
                              children: [
                                Expanded(
                                  child: Text(
                                    tr('podcastSpeed'),
                                    style: TextStyle(
                                      fontSize: 13,
                                      fontWeight: FontWeight.w700,
                                      color: c.ink,
                                    ),
                                  ),
                                ),
                                Row(
                                  children: [
                                    speedButton(
                                      Icons.remove_rounded,
                                      speedIndex > 0,
                                      () => onRate(
                                        podcastSpeeds[speedIndex - 1],
                                      ),
                                    ),
                                    SizedBox(
                                      width: 54,
                                      child: Text(
                                        formatPodcastSpeed(speed),
                                        textAlign: TextAlign.center,
                                        style: TextStyle(
                                          fontSize: 13,
                                          fontWeight: FontWeight.w800,
                                          color: c.ink,
                                          fontFeatures: const [
                                            FontFeature.tabularFigures(),
                                          ],
                                        ),
                                      ),
                                    ),
                                    speedButton(
                                      Icons.add_rounded,
                                      speedIndex < podcastSpeeds.length - 1,
                                      () => onRate(
                                        podcastSpeeds[speedIndex + 1],
                                      ),
                                    ),
                                  ],
                                ),
                              ],
                            ),
                          ),
                          divider(),
                          switchRow(
                            label: tr('podcastAutoplay'),
                            value: autoplay,
                            disabled: autoplayDisabled,
                            onChanged: onAutoplay,
                          ),
                          divider(),
                          switchRow(
                            label: tr('podcastPauseEachLine'),
                            value: pauseEachLine,
                            onChanged: onPauseEachLine,
                          ),
                          divider(),
                          switchRow(
                            label: tr('podcastLoopLine'),
                            value: loopLine,
                            onChanged: onLoopLine,
                          ),
                          divider(),
                          switchRow(
                            label: tr('podcastTranslation'),
                            value: translation,
                            onChanged: onTranslation,
                          ),
                        ],
                      ),
                    ),
                    if (loopLine)
                      Padding(
                        padding: const EdgeInsets.fromLTRB(4, 8, 4, 0),
                        child: Text(
                          tr('podcastLoopLineHint'),
                          style: TextStyle(
                            fontSize: 11,
                            height: 1.45,
                            color: c.inkMuted,
                          ),
                        ),
                      )
                    else if (pauseEachLine)
                      Padding(
                        padding: const EdgeInsets.fromLTRB(4, 8, 4, 0),
                        child: Text(
                          tr('podcastShadowingHint'),
                          style: TextStyle(
                            fontSize: 11,
                            height: 1.45,
                            color: c.inkMuted,
                          ),
                        ),
                      ),
                    Padding(
                      padding: const EdgeInsets.fromLTRB(2, 16, 2, 6),
                      child: Text(
                        tr('podcastDigitalHumanSection'),
                        style: TextStyle(
                          fontSize: 11,
                          fontWeight: FontWeight.w900,
                          letterSpacing: 0.2,
                          color: c.inkMuted,
                        ),
                      ),
                    ),
                    Container(
                      padding: const EdgeInsets.symmetric(
                        horizontal: 12,
                        vertical: 8,
                      ),
                      decoration: BoxDecoration(
                        color: c.cardAlt,
                        borderRadius: BorderRadius.circular(18),
                        border: Border.all(color: c.cardBorder),
                      ),
                      child: Column(
                        children: [
                          GestureDetector(
                            onTap: generating ? null : onGenerate,
                            behavior: HitTestBehavior.opaque,
                            child: Padding(
                              padding: const EdgeInsets.symmetric(vertical: 8),
                              child: Text(
                                generating
                                    ? tr('podcastGenerating')
                                    : tr('podcastGenerateEpisode'),
                                style: TextStyle(
                                  fontSize: 13,
                                  fontWeight: FontWeight.w800,
                                  color: generating ? c.inkMuted : c.ink,
                                ),
                              ),
                            ),
                          ),
                          Text(
                            tr('podcastBackground'),
                            textAlign: TextAlign.center,
                            style: TextStyle(
                              fontSize: 11,
                              color: c.inkMuted,
                            ),
                          ),
                          const SizedBox(height: 6),
                        ],
                      ),
                    ),
                  ],
                ),
              ),
            ),
            const SizedBox(height: 10),
            PrimaryButton(
              label: tr('podcastDone'),
              onPressed: onClose,
              padding: const EdgeInsets.symmetric(vertical: 13),
            ),
          ],
        ),
      ),
    );
  }
}
