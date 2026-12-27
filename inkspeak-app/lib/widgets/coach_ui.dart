import 'package:flutter/material.dart';

import '../core/context_ext.dart';
import '../core/theme.dart';
import 'cozy_ui.dart';

enum CozyTone { neutral, terra, amber, sky, sage, violet }

CozyTint cozyToneColors(InkColors c, CozyTone tone) {
  switch (tone) {
    case CozyTone.terra:
      return CozyTint(bg: c.accentSoft, stamp: c.accentDeep);
    case CozyTone.amber:
      return CozyTint(bg: c.amberSoft, stamp: c.amberDeep);
    case CozyTone.sky:
      return CozyTint(bg: c.skySoft, stamp: c.skyDeep);
    case CozyTone.sage:
      return CozyTint(bg: c.sageSoft, stamp: c.sageDeep);
    case CozyTone.violet:
      return CozyTint(bg: c.violetSoft, stamp: c.violetDeep);
    case CozyTone.neutral:
      return CozyTint(bg: c.chipBg, stamp: c.inkLight);
  }
}

class CozyBackButton extends StatelessWidget {
  const CozyBackButton({super.key, this.onTap});

  final VoidCallback? onTap;

  @override
  Widget build(BuildContext context) {
    final c = context.ink;
    final label = MaterialLocalizations.of(context).backButtonTooltip;
    return CozyPressable(
      onTap: onTap ?? () => Navigator.of(context).maybePop(),
      scaleTo: 0.92,
      semanticLabel: label,
      child: Container(
        width: 34,
        height: 34,
        alignment: Alignment.center,
        decoration: BoxDecoration(
          color: c.card,
          shape: BoxShape.circle,
          border: Border.all(color: c.cardBorder),
          boxShadow: [
            BoxShadow(
              color: c.shadow.withOpacity(c.shadowOpacity * 0.4),
              blurRadius: 8,
              offset: const Offset(0, 3),
            ),
          ],
        ),
        child: Icon(Icons.chevron_left_rounded, size: 22, color: c.ink),
      ),
    );
  }
}

class CozyHeader extends StatelessWidget {
  const CozyHeader({
    super.key,
    required this.title,
    this.onBack,
    this.right,
    this.subtitle,
    this.titleSize = 19,
  });

  final String title;
  final VoidCallback? onBack;
  final Widget? right;
  final String? subtitle;
  final double titleSize;

  @override
  Widget build(BuildContext context) {
    final c = context.ink;
    return Padding(
      padding: const EdgeInsets.fromLTRB(16, 4, 16, 10),
      child: Row(
        children: [
          if (onBack != null) CozyBackButton(onTap: onBack),
          if (onBack != null) const SizedBox(width: 10),
          Expanded(
            child: Column(
              mainAxisSize: MainAxisSize.min,
              crossAxisAlignment: CrossAxisAlignment.start,
              children: [
                Text(
                  title,
                  maxLines: 1,
                  overflow: TextOverflow.ellipsis,
                  style: serifText(
                    fontSize: titleSize,
                    fontWeight: FontWeight.w800,
                    color: c.ink,
                    height: 1.25,
                  ),
                ),
                if (subtitle != null && subtitle!.isNotEmpty)
                  Padding(
                    padding: const EdgeInsets.only(top: 1),
                    child: Text(
                      subtitle!,
                      maxLines: 1,
                      overflow: TextOverflow.ellipsis,
                      style: TextStyle(
                        fontSize: 10.5,
                        height: 1.35,
                        fontWeight: FontWeight.w600,
                        color: c.inkMuted,
                      ),
                    ),
                  ),
              ],
            ),
          ),
          if (right != null)
            Padding(padding: const EdgeInsets.only(left: 8), child: right),
        ],
      ),
    );
  }
}

class CozyTextAction extends StatelessWidget {
  const CozyTextAction({
    super.key,
    required this.label,
    required this.onTap,
    this.color,
    this.icon,
  });

  final String label;
  final VoidCallback? onTap;
  final Color? color;
  final IconData? icon;

  @override
  Widget build(BuildContext context) {
    final c = context.ink;
    final fg = color ?? c.accentDeep;
    return Opacity(
      opacity: onTap == null ? 0.45 : 1,
      child: CozyPressable(
        onTap: onTap,
        scaleTo: 0.94,
        semanticLabel: label,
        child: Padding(
          padding: const EdgeInsets.symmetric(horizontal: 4, vertical: 8),
          child: Row(
            mainAxisSize: MainAxisSize.min,
            children: [
              if (icon != null) ...[
                Icon(icon, size: 14, color: fg),
                const SizedBox(width: 4),
              ],
              Text(
                label,
                style: TextStyle(
                  fontSize: 12.5,
                  height: 1.35,
                  fontWeight: FontWeight.w800,
                  color: fg,
                ),
              ),
            ],
          ),
        ),
      ),
    );
  }
}

class CozyBadge extends StatelessWidget {
  const CozyBadge({
    super.key,
    required this.label,
    this.tone = CozyTone.neutral,
    this.icon,
  });

  final String label;
  final CozyTone tone;
  final IconData? icon;

  @override
  Widget build(BuildContext context) {
    final tint = cozyToneColors(context.ink, tone);
    return Container(
      padding: const EdgeInsets.symmetric(horizontal: 7, vertical: 2.5),
      decoration: BoxDecoration(
        color: tint.bg,
        borderRadius: BorderRadius.circular(999),
      ),
      child: Row(
        mainAxisSize: MainAxisSize.min,
        children: [
          if (icon != null) ...[
            Icon(icon, size: 11, color: tint.stamp),
            const SizedBox(width: 3),
          ],
          Text(
            label,
            style: TextStyle(
              fontSize: 9.8,
              height: 1.3,
              fontWeight: FontWeight.w800,
              letterSpacing: 0.1,
              color: tint.stamp,
            ),
          ),
        ],
      ),
    );
  }
}

class CozySectionLabel extends StatelessWidget {
  const CozySectionLabel(
    this.title, {
    super.key,
    this.action,
    this.padding,
  });

  final String title;
  final Widget? action;
  final EdgeInsetsGeometry? padding;

  @override
  Widget build(BuildContext context) {
    final c = context.ink;
    return Padding(
      padding: padding ?? const EdgeInsets.fromLTRB(2, 15, 2, 7),
      child: Row(
        children: [
          Text(
            title,
            style: TextStyle(
              fontSize: 12.5,
              height: 1.4,
              fontWeight: FontWeight.w800,
              letterSpacing: 0.1,
              color: c.ink,
            ),
          ),
          const SizedBox(width: 7),
          Expanded(child: Container(height: 1, color: c.line)),
          if (action != null) ...[
            const SizedBox(width: 8),
            action!,
          ],
        ],
      ),
    );
  }
}

class CozyGroup extends StatelessWidget {
  const CozyGroup({super.key, required this.children, this.margin});

  final List<Widget> children;
  final EdgeInsetsGeometry? margin;

  @override
  Widget build(BuildContext context) {
    final c = context.ink;
    final divided = <Widget>[];
    for (var i = 0; i < children.length; i++) {
      if (i > 0) divided.add(Container(height: 1, color: c.line));
      divided.add(children[i]);
    }
    return Container(
      margin: margin ?? const EdgeInsets.only(bottom: 2),
      clipBehavior: Clip.antiAlias,
      decoration: BoxDecoration(
        color: c.card,
        borderRadius: BorderRadius.circular(20),
        border: Border.all(color: c.cardBorder),
        boxShadow: [
          BoxShadow(
            color: c.shadow.withOpacity(c.shadowOpacity * 0.45),
            blurRadius: 14,
            offset: const Offset(0, 6),
          ),
        ],
      ),
      child: Column(children: divided),
    );
  }
}

class CozyRow extends StatelessWidget {
  const CozyRow({
    super.key,
    required this.title,
    this.icon,
    this.tone = CozyTone.neutral,
    this.subtitle,
    this.meta,
    this.badge,
    this.badgeTone = CozyTone.sage,
    this.right,
    this.onTap,
    this.onLongPress,
    this.selected = false,
    this.showChevron = true,
    this.padding,
  });

  final String title;
  final IconData? icon;
  final CozyTone tone;
  final String? subtitle;
  final String? meta;
  final String? badge;
  final CozyTone badgeTone;
  final Widget? right;
  final VoidCallback? onTap;
  final VoidCallback? onLongPress;
  final bool selected;
  final bool showChevron;
  final EdgeInsetsGeometry? padding;

  @override
  Widget build(BuildContext context) {
    final c = context.ink;
    final tint = cozyToneColors(c, tone);
    final iconNode = icon == null
        ? null
        : Container(
            width: 34,
            height: 34,
            alignment: Alignment.center,
            decoration: BoxDecoration(
              color: tint.bg,
              borderRadius: BorderRadius.circular(12),
            ),
            child: Icon(icon, size: 18, color: tint.stamp),
          );
    final main = Container(
      color: selected ? c.accentSoft : Colors.transparent,
      padding: padding ??
          EdgeInsets.fromLTRB(13, 11, right != null ? 4 : 13, 11),
      child: Row(
        children: [
          if (iconNode != null) ...[
            iconNode,
            const SizedBox(width: 10),
          ],
          Expanded(
            child: Column(
              crossAxisAlignment: CrossAxisAlignment.start,
              children: [
                Row(
                  children: [
                    Flexible(
                      child: Text(
                        title,
                        maxLines: 1,
                        overflow: TextOverflow.ellipsis,
                        style: TextStyle(
                          fontSize: 13.5,
                          height: 1.4,
                          fontWeight: FontWeight.w800,
                          color: c.ink,
                        ),
                      ),
                    ),
                    if (badge != null)
                      Padding(
                        padding: const EdgeInsets.only(left: 6),
                        child: CozyBadge(label: badge!, tone: badgeTone),
                      ),
                  ],
                ),
                if (subtitle != null && subtitle!.isNotEmpty)
                  Padding(
                    padding: const EdgeInsets.only(top: 2),
                    child: Text(
                      subtitle!,
                      maxLines: 2,
                      overflow: TextOverflow.ellipsis,
                      style: TextStyle(
                        fontSize: 11.5,
                        height: 1.45,
                        fontWeight: FontWeight.w500,
                        color: c.inkLight,
                      ),
                    ),
                  ),
                if (meta != null && meta!.isNotEmpty)
                  Padding(
                    padding: const EdgeInsets.only(top: 3),
                    child: Text(
                      meta!,
                      maxLines: 1,
                      overflow: TextOverflow.ellipsis,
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
          if (right == null && onTap != null && showChevron)
            Padding(
              padding: const EdgeInsets.only(left: 6),
              child: Icon(
                Icons.chevron_right_rounded,
                size: 19,
                color: c.inkMuted,
              ),
            ),
        ],
      ),
    );

    if (onTap == null && onLongPress == null) {
      if (right == null) return main;
      return Row(
        children: [
          Expanded(child: main),
          Padding(padding: const EdgeInsets.only(right: 8), child: right!),
        ],
      );
    }

    final pressable = CozyPressable(
      onTap: onTap,
      onLongPress: onLongPress,
      scaleTo: 0.995,
      child: main,
    );
    if (right == null) return pressable;
    return Row(
      children: [
        Expanded(child: pressable),
        Padding(padding: const EdgeInsets.only(right: 8), child: right!),
      ],
    );
  }
}

class CozyDashedAction extends StatelessWidget {
  const CozyDashedAction({
    super.key,
    required this.label,
    required this.onTap,
    this.icon = Icons.add_rounded,
    this.subtitle,
    this.margin,
  });

  final String label;
  final VoidCallback onTap;
  final IconData icon;
  final String? subtitle;
  final EdgeInsetsGeometry? margin;

  @override
  Widget build(BuildContext context) {
    final c = context.ink;
    return Padding(
      padding: margin ?? const EdgeInsets.only(top: 8),
      child: CustomPaint(
        foregroundPainter: _DashedRRectPainter(
          color: c.accent.withOpacity(0.65),
          radius: 20,
        ),
        child: CozyPressable(
          onTap: onTap,
          scaleTo: 0.98,
          semanticLabel: label,
          child: Container(
            padding: const EdgeInsets.symmetric(horizontal: 13, vertical: 12),
            decoration: BoxDecoration(
              color: c.card,
              borderRadius: BorderRadius.circular(20),
            ),
            child: Row(
              children: [
                Container(
                  width: 34,
                  height: 34,
                  alignment: Alignment.center,
                  decoration: BoxDecoration(
                    color: c.accentSoft,
                    borderRadius: BorderRadius.circular(12),
                  ),
                  child: Icon(icon, size: 18, color: c.accentDeep),
                ),
                const SizedBox(width: 10),
                Expanded(
                  child: Column(
                    crossAxisAlignment: CrossAxisAlignment.start,
                    children: [
                      Text(
                        label,
                        style: TextStyle(
                          fontSize: 13.5,
                          height: 1.4,
                          fontWeight: FontWeight.w800,
                          color: c.accentDeep,
                        ),
                      ),
                      if (subtitle != null && subtitle!.isNotEmpty)
                        Padding(
                          padding: const EdgeInsets.only(top: 2),
                          child: Text(
                            subtitle!,
                            style: TextStyle(
                              fontSize: 11,
                              height: 1.4,
                              fontWeight: FontWeight.w500,
                              color: c.inkMuted,
                            ),
                          ),
                        ),
                    ],
                  ),
                ),
                const SizedBox(width: 6),
                Icon(Icons.arrow_forward_rounded,
                    size: 16, color: c.accentDeep),
              ],
            ),
          ),
        ),
      ),
    );
  }
}

class _DashedRRectPainter extends CustomPainter {
  const _DashedRRectPainter({
    required this.color,
    required this.radius,
  });

  final Color color;
  final double radius;

  @override
  void paint(Canvas canvas, Size size) {
    const strokeWidth = 1.4;
    const inset = strokeWidth / 2;
    final path = Path()
      ..addRRect(
        RRect.fromRectAndRadius(
          Rect.fromLTWH(
            inset,
            inset,
            size.width - strokeWidth,
            size.height - strokeWidth,
          ),
          Radius.circular(radius),
        ),
      );
    final paint = Paint()
      ..color = color
      ..style = PaintingStyle.stroke
      ..strokeWidth = strokeWidth
      ..strokeCap = StrokeCap.round;
    for (final metric in path.computeMetrics()) {
      var distance = 0.0;
      while (distance < metric.length) {
        final end = (distance + 5).clamp(0.0, metric.length).toDouble();
        canvas.drawPath(metric.extractPath(distance, end), paint);
        distance += 9;
      }
    }
  }

  @override
  bool shouldRepaint(covariant _DashedRRectPainter oldDelegate) =>
      oldDelegate.color != color ||
      oldDelegate.radius != radius;
}

class CozyNotice extends StatelessWidget {
  const CozyNotice({
    super.key,
    required this.tone,
    required this.icon,
    required this.title,
    required this.body,
    this.action,
    this.margin,
  });

  final CozyTone tone;
  final IconData icon;
  final String title;
  final String body;
  final Widget? action;
  final EdgeInsetsGeometry? margin;

  @override
  Widget build(BuildContext context) {
    final c = context.ink;
    final tint = cozyToneColors(c, tone);
    return Container(
      margin: margin,
      padding: const EdgeInsets.all(13),
      decoration: BoxDecoration(
        color: tint.bg,
        borderRadius: BorderRadius.circular(18),
        border: Border.all(
          color: tone == CozyTone.amber
              ? c.noticeBorder
              : tint.stamp.withOpacity(c.isDark ? 0.35 : 0.22),
        ),
      ),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          Row(
            children: [
              Icon(icon, size: 16, color: tint.stamp),
              const SizedBox(width: 7),
              Expanded(
                child: Text(
                  title,
                  style: TextStyle(
                    fontSize: 13,
                    height: 1.4,
                    fontWeight: FontWeight.w800,
                    color: tint.stamp,
                  ),
                ),
              ),
            ],
          ),
          const SizedBox(height: 5),
          Text(
            body,
            style: TextStyle(
              fontSize: 11.5,
              height: 1.55,
              fontWeight: FontWeight.w500,
              color: c.inkLight,
            ),
          ),
          if (action != null)
            Padding(padding: const EdgeInsets.only(top: 10), child: action),
        ],
      ),
    );
  }
}

class CozyPrimaryButton extends StatelessWidget {
  const CozyPrimaryButton({
    super.key,
    required this.label,
    required this.onTap,
    this.busy = false,
    this.enabled = true,
    this.icon,
  });

  final String label;
  final VoidCallback? onTap;
  final bool busy;
  final bool enabled;
  final IconData? icon;

  @override
  Widget build(BuildContext context) {
    final c = context.ink;
    final active = enabled && !busy && onTap != null;
    return Opacity(
      opacity: active ? 1 : 0.45,
      child: CozyPressable(
        onTap: active ? onTap : null,
        scaleTo: 0.985,
        semanticLabel: label,
        child: Container(
          constraints: const BoxConstraints(minHeight: 48),
          alignment: Alignment.center,
          padding: const EdgeInsets.symmetric(horizontal: 18, vertical: 12),
          decoration: BoxDecoration(
            color: c.ctaBg,
            borderRadius: BorderRadius.circular(999),
            boxShadow: active
                ? [
                    BoxShadow(
                      color: Colors.black
                          .withOpacity(c.isDark ? 0.35 : 0.18),
                      blurRadius: 10,
                      offset: const Offset(0, 6),
                    ),
                  ]
                : null,
          ),
          child: busy
              ? SizedBox(
                  width: 18,
                  height: 18,
                  child: CircularProgressIndicator(
                    strokeWidth: 2,
                    color: c.ctaText,
                  ),
                )
              : Row(
                  mainAxisAlignment: MainAxisAlignment.center,
                  children: [
                    Text(
                      label,
                      style: TextStyle(
                        fontSize: 14,
                        height: 1.35,
                        fontWeight: FontWeight.w800,
                        letterSpacing: 0.2,
                        color: c.ctaText,
                      ),
                    ),
                    if (icon != null) ...[
                      const SizedBox(width: 7),
                      Icon(icon, size: 16, color: c.ctaText),
                    ],
                  ],
                ),
        ),
      ),
    );
  }
}

class CozySecondaryButton extends StatelessWidget {
  const CozySecondaryButton({
    super.key,
    required this.label,
    required this.onTap,
    this.icon,
  });

  final String label;
  final VoidCallback? onTap;
  final IconData? icon;

  @override
  Widget build(BuildContext context) {
    final c = context.ink;
    return Opacity(
      opacity: onTap == null ? 0.45 : 1,
      child: CozyPressable(
        onTap: onTap,
        scaleTo: 0.985,
        semanticLabel: label,
        child: Container(
          constraints: const BoxConstraints(minHeight: 48),
          alignment: Alignment.center,
          padding: const EdgeInsets.symmetric(horizontal: 18, vertical: 12),
          decoration: BoxDecoration(
            color: c.card,
            borderRadius: BorderRadius.circular(999),
            border: Border.all(color: c.cardBorder),
          ),
          child: Row(
            mainAxisAlignment: MainAxisAlignment.center,
            children: [
              if (icon != null) ...[
                Icon(icon, size: 16, color: c.ink),
                const SizedBox(width: 6),
              ],
              Text(
                label,
                style: TextStyle(
                  fontSize: 14,
                  height: 1.35,
                  fontWeight: FontWeight.w800,
                  color: c.ink,
                ),
              ),
            ],
          ),
        ),
      ),
    );
  }
}

class CozyStatTile extends StatelessWidget {
  const CozyStatTile({
    super.key,
    required this.value,
    required this.label,
  });

  final String value;
  final String label;

  @override
  Widget build(BuildContext context) {
    final c = context.ink;
    return Container(
      padding: const EdgeInsets.symmetric(horizontal: 8, vertical: 9),
      decoration: BoxDecoration(
        color: c.cardAlt,
        borderRadius: BorderRadius.circular(14),
        border: Border.all(color: c.line),
      ),
      child: Column(
        children: [
          Text(
            value,
            style: TextStyle(
              fontSize: 18,
              height: 1.2,
              fontWeight: FontWeight.w800,
              color: c.ink,
            ),
          ),
          const SizedBox(height: 2),
          Text(
            label,
            maxLines: 1,
            overflow: TextOverflow.ellipsis,
            style: TextStyle(
              fontSize: 10,
              height: 1.3,
              fontWeight: FontWeight.w600,
              color: c.inkMuted,
            ),
          ),
        ],
      ),
    );
  }
}

class PersonaAvatar extends StatelessWidget {
  const PersonaAvatar({
    super.key,
    required this.name,
    this.size = 34,
    this.tone = CozyTone.sky,
  });

  final String name;
  final double size;
  final CozyTone tone;

  @override
  Widget build(BuildContext context) {
    final tint = cozyToneColors(context.ink, tone);
    final initial = name.trim().isEmpty ? 'C' : name.trim()[0].toUpperCase();
    return Container(
      width: size,
      height: size,
      alignment: Alignment.center,
      decoration: BoxDecoration(
        color: tint.bg,
        shape: BoxShape.circle,
      ),
      child: Text(
        initial,
        style: TextStyle(
          fontSize: size * 0.42,
          fontWeight: FontWeight.w800,
          color: tint.stamp,
        ),
      ),
    );
  }
}
