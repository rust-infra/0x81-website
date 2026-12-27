import 'dart:math' as math;

import 'package:flutter/material.dart';

import '../core/context_ext.dart';
import '../core/theme.dart';

class CozyPressable extends StatefulWidget {
  const CozyPressable({
    super.key,
    required this.child,
    this.onTap,
    this.onLongPress,
    this.scaleTo = 0.97,
    this.semanticLabel,
  });

  final Widget child;
  final VoidCallback? onTap;
  final VoidCallback? onLongPress;
  final double scaleTo;
  final String? semanticLabel;

  @override
  State<CozyPressable> createState() => _CozyPressableState();
}

class _CozyPressableState extends State<CozyPressable> {
  bool _pressed = false;

  void _setPressed(bool value) {
    if (_pressed == value) return;
    setState(() => _pressed = value);
  }

  @override
  Widget build(BuildContext context) {
    final enabled = widget.onTap != null || widget.onLongPress != null;
    return Semantics(
      button: enabled,
      label: widget.semanticLabel,
      excludeSemantics: widget.semanticLabel != null,
      child: GestureDetector(
        behavior: HitTestBehavior.opaque,
        onTap: widget.onTap,
        onLongPress: widget.onLongPress,
        onTapDown: enabled ? (_) => _setPressed(true) : null,
        onTapUp: enabled ? (_) => _setPressed(false) : null,
        onTapCancel: enabled ? () => _setPressed(false) : null,
        child: AnimatedScale(
          scale: _pressed ? widget.scaleTo : 1,
          duration: const Duration(milliseconds: 110),
          curve: Curves.easeOut,
          child: widget.child,
        ),
      ),
    );
  }
}

class BrandMark extends StatelessWidget {
  const BrandMark({super.key, this.size = 37});

  final double size;

  @override
  Widget build(BuildContext context) {
    final c = context.ink;
    return Container(
      width: size,
      height: size,
      alignment: Alignment.center,
      decoration: BoxDecoration(
        shape: BoxShape.circle,
        gradient: RadialGradient(
          center: const Alignment(-0.36, -0.52),
          radius: 0.95,
          colors: [
            const Color(0xFFF08A68),
            c.brandBg,
            const Color(0xFFBC4A34),
          ],
        ),
        boxShadow: [
          BoxShadow(
            color: const Color(0xFFBE4A35).withOpacity(0.28),
            blurRadius: 12,
            offset: const Offset(0, 6),
          ),
        ],
      ),
      child: Icon(Icons.mic_rounded, size: size * 0.52, color: c.brandFg),
    );
  }
}

class PulseDot extends StatefulWidget {
  const PulseDot({
    super.key,
    required this.color,
    this.reduceMotion = false,
  });

  final Color color;
  final bool reduceMotion;

  @override
  State<PulseDot> createState() => _PulseDotState();
}

class _PulseDotState extends State<PulseDot>
    with SingleTickerProviderStateMixin {
  late final AnimationController _controller;

  @override
  void initState() {
    super.initState();
    _controller = AnimationController(
      vsync: this,
      duration: const Duration(milliseconds: 1200),
    );
    if (!widget.reduceMotion) _controller.repeat();
  }

  @override
  void didUpdateWidget(covariant PulseDot oldWidget) {
    super.didUpdateWidget(oldWidget);
    if (widget.reduceMotion) {
      _controller.stop();
      _controller.value = 0;
    } else if (!_controller.isAnimating) {
      _controller.repeat();
    }
  }

  @override
  void dispose() {
    _controller.dispose();
    super.dispose();
  }

  @override
  Widget build(BuildContext context) {
    return SizedBox(
      width: 8,
      height: 8,
      child: AnimatedBuilder(
        animation: _controller,
        builder: (context, child) {
          final t = Curves.easeOutQuad.transform(_controller.value);
          return Stack(
            alignment: Alignment.center,
            children: [
              if (!widget.reduceMotion)
                Transform.scale(
                  scale: 1 + 1.4 * t,
                  child: Opacity(
                    opacity: 0.38 * (1 - t),
                    child: Container(
                      width: 6,
                      height: 6,
                      decoration: BoxDecoration(
                        color: widget.color,
                        shape: BoxShape.circle,
                      ),
                    ),
                  ),
                ),
              Container(
                width: 6,
                height: 6,
                decoration: BoxDecoration(
                  color: widget.color,
                  shape: BoxShape.circle,
                ),
              ),
            ],
          );
        },
      ),
    );
  }
}

class QuotaPill extends StatelessWidget {
  const QuotaPill({
    super.key,
    this.label,
    this.value,
    this.limit,
    this.icon = Icons.auto_awesome_rounded,
    this.compact = false,
  });

  final String? label;
  final int? value;
  final int? limit;
  final IconData? icon;
  final bool compact;

  @override
  Widget build(BuildContext context) {
    final c = context.ink;
    final hasValue = value != null;
    return Container(
      constraints: BoxConstraints(minHeight: compact ? 29 : 32),
      padding: EdgeInsets.fromLTRB(
          compact ? 10 : 9, compact ? 3 : 4, 11, compact ? 3 : 4),
      decoration: BoxDecoration(
        color: c.glassBg,
        borderRadius: BorderRadius.circular(999),
        border: Border.all(color: c.line),
        boxShadow: [
          BoxShadow(
            color: c.shadow.withOpacity(c.shadowOpacity * 0.55),
            blurRadius: 12,
            offset: const Offset(0, 5),
          ),
        ],
      ),
      child: Row(
        mainAxisSize: MainAxisSize.min,
        children: [
          if (!compact && icon != null) ...[
            Icon(icon, size: 12, color: c.accent),
            const SizedBox(width: 4),
          ],
          if (label != null)
            Text(
              label!,
              style: TextStyle(
                fontSize: 10.5,
                height: 1.3,
                fontWeight: FontWeight.w700,
                color: c.inkLight,
              ),
            ),
          if (hasValue)
            Padding(
              padding: const EdgeInsets.only(left: 4),
              child: Text(
                '$value',
                style: TextStyle(
                  fontSize: 14,
                  height: 1.2,
                  fontWeight: FontWeight.w800,
                  color: c.ink,
                ),
              ),
            ),
          if (limit != null)
            Padding(
              padding: const EdgeInsets.only(left: 2),
              child: Text(
                '/ $limit',
                style: TextStyle(
                  fontSize: 10,
                  height: 1.3,
                  fontWeight: FontWeight.w700,
                  color: c.inkMuted,
                ),
              ),
            ),
          if (!hasValue && label == null)
            Text(
              '—',
              style: TextStyle(
                fontSize: 11,
                height: 1.3,
                fontWeight: FontWeight.w700,
                color: c.inkMuted,
              ),
            ),
        ],
      ),
    );
  }
}

({String lead, String highlight}) splitHeroTitle(String title) {
  final sep = title.lastIndexOf(' · ');
  if (sep > 0) {
    return (
      lead: title.substring(0, sep + 3),
      highlight: title.substring(sep + 3).trim(),
    );
  }
  final words = title.trim().split(RegExp(r'\s+'));
  if (words.length > 1) {
    return (
      lead: '${words.sublist(0, words.length - 1).join(' ')} ',
      highlight: words.last,
    );
  }
  return (lead: title, highlight: '');
}

class HeroTitle extends StatelessWidget {
  const HeroTitle({
    super.key,
    required this.title,
    this.fontSize = 20,
  });

  final String title;
  final double fontSize;

  @override
  Widget build(BuildContext context) {
    final c = context.ink;
    final parts = splitHeroTitle(title);
    final baseStyle = serifText(
      fontSize: fontSize,
      fontWeight: FontWeight.w800,
      color: c.ink,
      height: 1.3,
    );
    return Text.rich(
      TextSpan(
        style: baseStyle,
        children: [
          TextSpan(text: parts.lead),
          if (parts.highlight.isNotEmpty)
            WidgetSpan(
              alignment: PlaceholderAlignment.middle,
              child: Container(
                margin: const EdgeInsets.only(left: 1),
                padding: const EdgeInsets.symmetric(horizontal: 5, vertical: 1),
                decoration: BoxDecoration(
                  color: c.highlightSoft,
                  borderRadius: BorderRadius.circular(6),
                ),
                child: Text(
                  parts.highlight,
                  style: baseStyle.copyWith(color: c.accentDeep, height: 1.15),
                ),
              ),
            ),
        ],
      ),
    );
  }
}

class MetaChip extends StatelessWidget {
  const MetaChip({
    super.key,
    required this.label,
    this.icon,
    this.leading,
    this.iconColor,
  });

  final String label;
  final IconData? icon;
  final Widget? leading;
  final Color? iconColor;

  @override
  Widget build(BuildContext context) {
    if (label.isEmpty) return const SizedBox.shrink();
    final c = context.ink;
    return Container(
      constraints: const BoxConstraints(minHeight: 26),
      padding: const EdgeInsets.symmetric(horizontal: 9, vertical: 5),
      decoration: BoxDecoration(
        color: c.chipBg,
        borderRadius: BorderRadius.circular(999),
      ),
      child: Row(
        mainAxisSize: MainAxisSize.min,
        children: [
          if (leading != null)
            Padding(padding: const EdgeInsets.only(right: 5), child: leading),
          if (icon != null)
            Padding(
              padding: const EdgeInsets.only(right: 4),
              child: Icon(icon, size: 12, color: iconColor ?? c.inkMuted),
            ),
          Flexible(
            child: Text(
              label,
              maxLines: 1,
              overflow: TextOverflow.ellipsis,
              style: TextStyle(
                fontSize: 10.5,
                height: 1.35,
                fontWeight: FontWeight.w700,
                color: c.inkLight,
              ),
            ),
          ),
        ],
      ),
    );
  }
}

class RouteProgress extends StatelessWidget {
  const RouteProgress({
    super.key,
    required this.nodes,
    required this.filled,
  });

  final int nodes;
  final int filled;

  @override
  Widget build(BuildContext context) {
    final c = context.ink;
    final total = math.max(nodes, 1);
    final filledCount = filled.clamp(0, total).toInt();
    final current = filledCount < total ? filledCount : -1;
    final pct = total <= 1
        ? 1.0
        : (filledCount >= total ? 1.0 : filledCount / (total - 1));
    return SizedBox(
      height: 10,
      child: LayoutBuilder(
        builder: (context, constraints) {
          final lineWidth = math.max(0.0, constraints.maxWidth - 10);
          return Stack(
            alignment: Alignment.center,
            children: [
              Positioned(
                left: 5,
                right: 5,
                child: Container(
                  height: 2,
                  decoration: BoxDecoration(
                    color: c.line,
                    borderRadius: BorderRadius.circular(1),
                  ),
                ),
              ),
              Positioned(
                left: 5,
                child: Container(
                  width: lineWidth * pct,
                  height: 2,
                  decoration: BoxDecoration(
                    color: c.accent,
                    borderRadius: BorderRadius.circular(1),
                  ),
                ),
              ),
              Row(
                mainAxisAlignment: MainAxisAlignment.spaceBetween,
                children: List.generate(total, (index) {
                  if (index < filledCount) {
                    return Container(
                      width: 6,
                      height: 6,
                      decoration: BoxDecoration(
                        color: c.accent,
                        shape: BoxShape.circle,
                      ),
                    );
                  }
                  if (index == current) {
                    return Container(
                      width: 10,
                      height: 10,
                      decoration: BoxDecoration(
                        color: c.card,
                        shape: BoxShape.circle,
                        border: Border.all(color: c.accent, width: 2),
                      ),
                    );
                  }
                  return Container(
                    width: 6,
                    height: 6,
                    decoration: BoxDecoration(
                      color: c.line,
                      shape: BoxShape.circle,
                    ),
                  );
                }),
              ),
            ],
          );
        },
      ),
    );
  }
}

class DashedRule extends StatelessWidget {
  const DashedRule({super.key, required this.color, this.height = 2});

  final Color color;
  final double height;

  @override
  Widget build(BuildContext context) {
    return SizedBox(
      width: double.infinity,
      height: height,
      child: CustomPaint(painter: _DashedRulePainter(color)),
    );
  }
}

class _DashedRulePainter extends CustomPainter {
  const _DashedRulePainter(this.color);

  final Color color;

  @override
  void paint(Canvas canvas, Size size) {
    final paint = Paint()
      ..color = color
      ..style = PaintingStyle.stroke
      ..strokeWidth = 1.5
      ..strokeCap = StrokeCap.round;
    final y = size.height / 2;
    const dash = 2.0;
    const gap = 2.0;
    for (double x = 0; x < size.width; x += dash + gap) {
      canvas.drawLine(
        Offset(x, y),
        Offset(math.min(x + dash, size.width), y),
        paint,
      );
    }
  }

  @override
  bool shouldRepaint(covariant _DashedRulePainter oldDelegate) =>
      oldDelegate.color != color;
}

class SectionHeading extends StatelessWidget {
  const SectionHeading({
    super.key,
    required this.title,
    this.meta,
    this.action,
    this.onAction,
    this.actionLabel,
    this.withArrow = false,
    this.large = false,
  });

  final String title;
  final String? meta;
  final String? action;
  final VoidCallback? onAction;
  final String? actionLabel;
  final bool withArrow;
  final bool large;

  @override
  Widget build(BuildContext context) {
    final c = context.ink;
    final titleWidget = Text(
      title,
      style: TextStyle(
        fontSize: 15,
        height: 1.33,
        fontWeight: FontWeight.w800,
        letterSpacing: 0.1,
        color: c.ink,
      ),
    );
    final rule = Expanded(
      child: Container(
        height: 0.7,
        margin: const EdgeInsets.symmetric(horizontal: 8),
        color: c.line,
      ),
    );
    Widget? trailing;
    if (action != null && onAction != null) {
      trailing = CozyPressable(
        onTap: onAction,
        scaleTo: 0.94,
        semanticLabel: actionLabel ?? action,
        child: Padding(
          padding: const EdgeInsets.symmetric(horizontal: 4, vertical: 4),
          child: Row(
            mainAxisSize: MainAxisSize.min,
            children: [
              Text(
                action!,
                style: TextStyle(
                  fontSize: 10.5,
                  height: 1.4,
                  fontWeight: FontWeight.w800,
                  color: c.accentDeep,
                ),
              ),
              if (withArrow) ...[
                const SizedBox(width: 2),
                Icon(Icons.arrow_forward_rounded,
                    size: 11, color: c.accentDeep),
              ],
            ],
          ),
        ),
      );
    } else if (meta != null) {
      trailing = Text(
        meta!,
        style: TextStyle(
          fontSize: 10,
          height: 1.4,
          fontWeight: FontWeight.w700,
          color: c.inkMuted,
        ),
      );
    }

    if (large && trailing != null) {
      return Padding(
        padding: const EdgeInsets.fromLTRB(2, 15, 2, 8),
        child: Column(
          crossAxisAlignment: CrossAxisAlignment.start,
          children: [
            Row(children: [titleWidget, rule]),
            Padding(
              padding: const EdgeInsets.only(top: 4),
              child: trailing,
            ),
          ],
        ),
      );
    }
    return Padding(
      padding: const EdgeInsets.fromLTRB(2, 15, 2, 8),
      child: Row(
        children: [
          titleWidget,
          rule,
          if (trailing != null) trailing,
        ],
      ),
    );
  }
}

class ModeTile extends StatelessWidget {
  const ModeTile({
    super.key,
    required this.icon,
    required this.iconBg,
    required this.iconColor,
    required this.background,
    required this.title,
    required this.desc,
    required this.onTap,
    this.wide = false,
  });

  final IconData icon;
  final Color iconBg;
  final Color iconColor;
  final Color background;
  final String title;
  final String desc;
  final VoidCallback onTap;
  final bool wide;

  @override
  Widget build(BuildContext context) {
    final c = context.ink;
    final iconBox = Container(
      width: 32,
      height: 32,
      alignment: Alignment.center,
      decoration: BoxDecoration(
        color: iconBg,
        borderRadius: BorderRadius.circular(11),
      ),
      child: Icon(icon, size: 17, color: iconColor),
    );
    final tileGradient = LinearGradient(
      begin: Alignment.topLeft,
      end: Alignment.bottomRight,
      colors: [
        background,
        Color.alphaBlend(background.withOpacity(0.5), c.card),
      ],
    );
    final tileShadow = [
      BoxShadow(
        color: c.shadow.withOpacity(c.shadowOpacity * 0.36),
        blurRadius: 14,
        offset: const Offset(0, 6),
      ),
    ];
    if (wide) {
      return CozyPressable(
        onTap: onTap,
        scaleTo: 0.98,
        semanticLabel: '$title, $desc',
        child: Container(
          padding: const EdgeInsets.symmetric(horizontal: 12, vertical: 12),
          decoration: BoxDecoration(
            gradient: tileGradient,
            borderRadius: BorderRadius.circular(22),
            border: Border.all(color: c.cardBorder),
            boxShadow: tileShadow,
          ),
          child: Row(
            children: [
              iconBox,
              const SizedBox(width: 10),
              Expanded(
                child: Column(
                  crossAxisAlignment: CrossAxisAlignment.start,
                  children: [
                    Text(
                      title,
                      maxLines: 1,
                      overflow: TextOverflow.ellipsis,
                      style: TextStyle(
                        fontSize: 13.5,
                        height: 1.33,
                        fontWeight: FontWeight.w800,
                        color: c.ink,
                      ),
                    ),
                    const SizedBox(height: 2),
                    Text(
                      desc,
                      maxLines: 2,
                      overflow: TextOverflow.ellipsis,
                      style: TextStyle(
                        fontSize: 10,
                        height: 1.4,
                        fontWeight: FontWeight.w600,
                        color: c.inkMuted,
                      ),
                    ),
                  ],
                ),
              ),
              const SizedBox(width: 6),
              Icon(Icons.arrow_forward_rounded, size: 14, color: c.inkMuted),
            ],
          ),
        ),
      );
    }
    return CozyPressable(
      onTap: onTap,
      scaleTo: 0.97,
      semanticLabel: '$title, $desc',
      child: Container(
        constraints: const BoxConstraints(minHeight: 104),
        padding: const EdgeInsets.all(11),
        decoration: BoxDecoration(
          gradient: tileGradient,
          borderRadius: BorderRadius.circular(22),
          border: Border.all(color: c.cardBorder),
          boxShadow: tileShadow,
        ),
        child: Column(
          crossAxisAlignment: CrossAxisAlignment.start,
          children: [
            Row(
              children: [
                iconBox,
                const Spacer(),
                Container(
                  width: 24,
                  height: 24,
                  alignment: Alignment.center,
                  decoration: BoxDecoration(
                    color: c.card.withOpacity(0.78),
                    shape: BoxShape.circle,
                    border: Border.all(color: c.cardBorder),
                  ),
                  child: Icon(
                    Icons.arrow_forward_rounded,
                    size: 13,
                    color: c.inkMuted,
                  ),
                ),
              ],
            ),
            const SizedBox(height: 10),
            Text(
              title,
              maxLines: 1,
              overflow: TextOverflow.ellipsis,
              style: TextStyle(
                fontSize: 13,
                height: 1.28,
                fontWeight: FontWeight.w800,
                color: c.ink,
              ),
            ),
            const SizedBox(height: 2),
            Text(
              desc,
              maxLines: 2,
              overflow: TextOverflow.ellipsis,
              style: TextStyle(
                fontSize: 10,
                height: 1.4,
                fontWeight: FontWeight.w600,
                color: c.inkMuted,
              ),
            ),
          ],
        ),
      ),
    );
  }
}

class JournalCard extends StatelessWidget {
  const JournalCard({
    super.key,
    required this.index,
    required this.title,
    required this.dateLabel,
    required this.meta,
    required this.stamp,
    required this.onTap,
    this.width = 214,
  });

  final int index;
  final String title;
  final String dateLabel;
  final String meta;
  final String stamp;
  final VoidCallback onTap;
  final double width;

  @override
  Widget build(BuildContext context) {
    final c = context.ink;
    final tint = c.journalTints[index % c.journalTints.length];
    return SizedBox(
      width: width,
      child: CozyPressable(
        onTap: onTap,
        scaleTo: 0.98,
        semanticLabel: '$title, $meta',
        child: Container(
          constraints: const BoxConstraints(minHeight: 128),
          clipBehavior: Clip.antiAlias,
          padding: const EdgeInsets.fromLTRB(13, 12, 13, 10),
          decoration: BoxDecoration(
            color: tint.bg,
            borderRadius: BorderRadius.circular(22),
            border: Border.all(color: c.cardBorder),
            boxShadow: [
              BoxShadow(
                color: c.shadow.withOpacity(c.shadowOpacity * 0.5),
                blurRadius: 16,
                offset: const Offset(0, 6),
              ),
            ],
          ),
          child: Stack(
            clipBehavior: Clip.none,
            children: [
              Column(
                crossAxisAlignment: CrossAxisAlignment.start,
                children: [
                  Text(
                    dateLabel.toUpperCase(),
                    style: TextStyle(
                      fontSize: 9,
                      height: 1.28,
                      fontWeight: FontWeight.w800,
                      letterSpacing: 0.8,
                      color: c.inkMuted,
                    ),
                  ),
                  const SizedBox(height: 4),
                  Padding(
                    padding: const EdgeInsets.only(right: 48),
                    child: Text(
                      title,
                      style: TextStyle(
                        fontSize: 13.5,
                        height: 1.32,
                        fontWeight: FontWeight.w800,
                        color: c.ink,
                      ),
                    ),
                  ),
                  const SizedBox(height: 4),
                  Text(
                    meta,
                    style: TextStyle(
                      fontSize: 10,
                      height: 1.35,
                      fontWeight: FontWeight.w700,
                      color: c.inkLight,
                    ),
                  ),
                  const SizedBox(height: 10),
                  DashedRule(color: c.perforation),
                  const SizedBox(height: 6),
                  Row(
                    children: [
                      Text(
                        'STUDY LOG',
                        style: TextStyle(
                          fontSize: 8,
                          height: 1.25,
                          fontWeight: FontWeight.w800,
                          letterSpacing: 0.7,
                          color: c.inkMuted,
                        ),
                      ),
                      const Spacer(),
                      Opacity(
                        opacity: 0.55,
                        child: Row(
                          crossAxisAlignment: CrossAxisAlignment.end,
                          children: [
                            for (final height in [5.0, 9.0, 6.0, 11.0, 7.0])
                              Container(
                                width: 2,
                                height: height,
                                margin:
                                    const EdgeInsets.symmetric(horizontal: 1),
                                decoration: BoxDecoration(
                                  color: c.inkLight,
                                  borderRadius: BorderRadius.circular(1),
                                ),
                              ),
                          ],
                        ),
                      ),
                    ],
                  ),
                ],
              ),
              Positioned(
                top: -1,
                right: -2,
                child: Transform.rotate(
                  angle: -9 * math.pi / 180,
                  child: Container(
                    width: 45,
                    height: 45,
                    alignment: Alignment.center,
                    decoration: BoxDecoration(
                      shape: BoxShape.circle,
                      border: Border.all(color: tint.stamp, width: 1.6),
                    ),
                    child: Container(
                      width: 37,
                      height: 37,
                      alignment: Alignment.center,
                      decoration: BoxDecoration(
                        shape: BoxShape.circle,
                        border: Border.all(color: tint.stamp),
                      ),
                      child: Column(
                        mainAxisSize: MainAxisSize.min,
                        children: [
                          Text(
                            stamp,
                            style: TextStyle(
                              fontSize: 9.5,
                              height: 1.15,
                              fontWeight: FontWeight.w800,
                              letterSpacing: 0.4,
                              color: tint.stamp,
                            ),
                          ),
                          Text(
                            'LOG',
                            style: TextStyle(
                              fontSize: 5.8,
                              height: 1.3,
                              fontWeight: FontWeight.w800,
                              letterSpacing: 0.6,
                              color: tint.stamp,
                            ),
                          ),
                        ],
                      ),
                    ),
                  ),
                ),
              ),
            ],
          ),
        ),
      ),
    );
  }
}

class RowIconButton extends StatelessWidget {
  const RowIconButton({
    super.key,
    required this.icon,
    required this.label,
    required this.onTap,
  });

  final IconData icon;
  final String label;
  final VoidCallback onTap;

  @override
  Widget build(BuildContext context) {
    final c = context.ink;
    return CozyPressable(
      onTap: onTap,
      scaleTo: 0.9,
      semanticLabel: label,
      child: Container(
        width: 28,
        height: 28,
        alignment: Alignment.center,
        decoration: BoxDecoration(
          color: c.cardAlt,
          shape: BoxShape.circle,
          border: Border.all(color: c.line),
        ),
        child: Icon(icon, size: 13, color: c.inkMuted),
      ),
    );
  }
}

class ScenarioRow extends StatelessWidget {
  const ScenarioRow({
    super.key,
    required this.icon,
    required this.tint,
    required this.title,
    required this.onTap,
    this.subtitle,
    this.meta,
    this.badge,
    this.right,
  });

  final IconData icon;
  final CozyTint tint;
  final String title;
  final String? subtitle;
  final String? meta;
  final String? badge;
  final Widget? right;
  final VoidCallback onTap;

  @override
  Widget build(BuildContext context) {
    final c = context.ink;
    return Row(
      children: [
        Expanded(
          child: CozyPressable(
            onTap: onTap,
            scaleTo: 0.99,
            semanticLabel: title,
            child: Padding(
              padding: const EdgeInsets.fromLTRB(12, 11, 4, 11),
              child: Row(
                children: [
                  Container(
                    width: 34,
                    height: 34,
                    alignment: Alignment.center,
                    decoration: BoxDecoration(
                      color: tint.bg,
                      borderRadius: BorderRadius.circular(13),
                    ),
                    child: Icon(icon, size: 17, color: tint.stamp),
                  ),
                  const SizedBox(width: 10),
                  Expanded(
                    child: Column(
                      crossAxisAlignment: CrossAxisAlignment.start,
                      children: [
                        Row(
                          children: [
                            Flexible(
                              child: Text(
                                title,
                                style: TextStyle(
                                  fontSize: 13,
                                  height: 1.38,
                                  fontWeight: FontWeight.w800,
                                  color: c.ink,
                                ),
                              ),
                            ),
                            if (badge != null) ...[
                              const SizedBox(width: 6),
                              Container(
                                padding: const EdgeInsets.symmetric(
                                    horizontal: 6, vertical: 2),
                                decoration: BoxDecoration(
                                  color: c.accentSoft,
                                  borderRadius: BorderRadius.circular(999),
                                ),
                                child: Text(
                                  badge!,
                                  style: TextStyle(
                                    fontSize: 9,
                                    height: 1.2,
                                    fontWeight: FontWeight.w800,
                                    letterSpacing: 0.2,
                                    color: c.accentDeep,
                                  ),
                                ),
                              ),
                            ],
                          ],
                        ),
                        if (subtitle != null)
                          Padding(
                            padding: const EdgeInsets.only(top: 2),
                            child: Text(
                              subtitle!,
                              style: TextStyle(
                                fontSize: 11,
                                height: 1.45,
                                fontWeight: FontWeight.w500,
                                color: c.inkLight,
                              ),
                            ),
                          ),
                        if (meta != null)
                          Padding(
                            padding: const EdgeInsets.only(top: 3),
                            child: Text(
                              meta!,
                              style: TextStyle(
                                fontSize: 10,
                                height: 1.4,
                                fontWeight: FontWeight.w600,
                                color: c.inkMuted,
                              ),
                            ),
                          ),
                      ],
                    ),
                  ),
                ],
              ),
            ),
          ),
        ),
        if (right != null)
          Padding(padding: const EdgeInsets.only(right: 11), child: right),
      ],
    );
  }
}
