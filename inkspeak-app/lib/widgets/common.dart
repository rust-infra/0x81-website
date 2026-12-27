import 'package:flutter/material.dart';
import 'package:flutter/services.dart';

import '../core/context_ext.dart';
import '../core/theme.dart';
import 'cozy_ui.dart';

/// Circular back button in the Cozy Diorama style (matches [CozyBackButton]).
class BackCircleButton extends StatelessWidget {
  const BackCircleButton({super.key, this.onTap, this.color});

  final VoidCallback? onTap;
  final Color? color;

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
        child: Icon(
          Icons.chevron_left_rounded,
          size: 22,
          color: color ?? c.ink,
        ),
      ),
    );
  }
}

/// Top page bar in the Cozy Diorama style (rounded sans title, soft subtitle).
class ScreenHeader extends StatelessWidget {
  const ScreenHeader({
    super.key,
    required this.title,
    this.onBack,
    this.right,
    this.showBack = false,
    this.subtitle,
    this.titleSize = 19,
  });

  final String title;
  final VoidCallback? onBack;
  final Widget? right;
  final bool showBack;
  final String? subtitle;
  final double titleSize;

  @override
  Widget build(BuildContext context) {
    final c = context.ink;
    return Padding(
      padding: const EdgeInsets.fromLTRB(16, 4, 16, 10),
      child: Row(
        children: [
          if (showBack) ...[
            BackCircleButton(onTap: onBack),
            const SizedBox(width: 10),
          ],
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
            Padding(padding: const EdgeInsets.only(left: 8), child: right!),
        ],
      ),
    );
  }
}

/// Section heading with a trailing hairline, matching [CozySectionLabel].
class SectionLabel extends StatelessWidget {
  const SectionLabel(this.text, {super.key, this.padding});

  final String text;
  final EdgeInsetsGeometry? padding;

  @override
  Widget build(BuildContext context) {
    final c = context.ink;
    return Padding(
      padding: padding ?? const EdgeInsets.fromLTRB(2, 15, 2, 7),
      child: Row(
        children: [
          Text(
            text,
            style: TextStyle(
              color: c.ink,
              fontSize: 12.5,
              height: 1.4,
              fontWeight: FontWeight.w800,
              letterSpacing: 0.1,
            ),
          ),
          const SizedBox(width: 7),
          Expanded(child: Container(height: 1, color: c.line)),
        ],
      ),
    );
  }
}

/// Rounded warm card grouping rows, matching [CozyGroup].
class InkGroup extends StatelessWidget {
  const InkGroup({super.key, required this.children, this.padding});

  final List<Widget> children;
  final EdgeInsetsGeometry? padding;

  @override
  Widget build(BuildContext context) {
    final c = context.ink;
    final divided = <Widget>[];
    for (var i = 0; i < children.length; i++) {
      if (i > 0) {
        if (padding != null) {
          divided.add(Padding(
            padding: const EdgeInsets.symmetric(horizontal: 14),
            child: Container(height: 1, color: c.line),
          ));
        } else {
          divided.add(Container(height: 1, color: c.line));
        }
      }
      divided.add(children[i]);
    }
    return Container(
      margin: const EdgeInsets.only(bottom: 2),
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
      clipBehavior: Clip.antiAlias,
      child: Column(children: divided),
    );
  }
}

/// Settings/data row in the Cozy Diorama style, matching [CozyRow].
class InkRow extends StatelessWidget {
  const InkRow({
    super.key,
    this.icon,
    required this.title,
    this.subtitle,
    this.meta,
    this.trailing,
    this.badge,
    this.onTap,
    this.onLongPress,
    this.dashed = false,
    this.selected = false,
  });

  final IconData? icon;
  final String title;
  final String? subtitle;
  final String? meta;
  final Widget? trailing;
  final String? badge;
  final VoidCallback? onTap;
  final VoidCallback? onLongPress;
  final bool dashed;
  final bool selected;

  @override
  Widget build(BuildContext context) {
    final c = context.ink;
    final content = Container(
      color: selected ? c.accentSoft : Colors.transparent,
      padding: const EdgeInsets.symmetric(horizontal: 13, vertical: 11),
      child: Row(
        children: [
          if (icon != null) ...[
            Container(
              width: 34,
              height: 34,
              alignment: Alignment.center,
              decoration: BoxDecoration(
                color: selected ? c.accentLight : c.tagBg,
                borderRadius: BorderRadius.circular(12),
              ),
              child: Icon(
                icon,
                size: 18,
                color: selected ? c.accentDeep : c.tagText,
              ),
            ),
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
                          color: c.ink,
                          fontSize: 13.5,
                          height: 1.4,
                          fontWeight: FontWeight.w800,
                        ),
                      ),
                    ),
                    if (badge != null) ...[
                      const SizedBox(width: 6),
                      Container(
                        padding: const EdgeInsets.symmetric(
                          horizontal: 7,
                          vertical: 2.5,
                        ),
                        decoration: BoxDecoration(
                          color: c.accentLight,
                          borderRadius: BorderRadius.circular(999),
                        ),
                        child: Text(
                          badge!,
                          style: TextStyle(
                            color: c.accentDeep,
                            fontSize: 9.5,
                            fontWeight: FontWeight.w800,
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
                      maxLines: 2,
                      overflow: TextOverflow.ellipsis,
                      style: TextStyle(
                        color: c.inkLight,
                        fontSize: 11.5,
                        height: 1.45,
                        fontWeight: FontWeight.w500,
                      ),
                    ),
                  ),
                if (meta != null)
                  Padding(
                    padding: const EdgeInsets.only(top: 3),
                    child: Text(
                      meta!,
                      maxLines: 1,
                      overflow: TextOverflow.ellipsis,
                      style: TextStyle(
                        color: c.inkMuted,
                        fontSize: 10,
                        height: 1.4,
                        fontWeight: FontWeight.w600,
                      ),
                    ),
                  ),
              ],
            ),
          ),
          if (trailing != null) ...[
            const SizedBox(width: 8),
            trailing!,
          ] else if (onTap != null) ...[
            const SizedBox(width: 6),
            Icon(
              Icons.chevron_right_rounded,
              size: 19,
              color: c.inkMuted,
            ),
          ],
        ],
      ),
    );
    final child = dashed
        ? CustomPaint(
            painter: _DashedBorderPainter(color: c.accent, radius: 16),
            child: content,
          )
        : content;
    if (onTap == null && onLongPress == null) return child;
    return CozyPressable(
      onTap: onTap,
      onLongPress: onLongPress,
      scaleTo: 0.995,
      child: child,
    );
  }
}

class _DashedBorderPainter extends CustomPainter {
  const _DashedBorderPainter({required this.color, required this.radius});

  final Color color;
  final double radius;

  @override
  void paint(Canvas canvas, Size size) {
    final paint = Paint()
      ..color = color
      ..style = PaintingStyle.stroke
      ..strokeWidth = 1.4;
    final rrect = RRect.fromRectAndRadius(
      Offset.zero & size,
      Radius.circular(radius),
    );
    final path = Path()..addRRect(rrect);
    for (final metric in path.computeMetrics()) {
      var distance = 0.0;
      while (distance < metric.length) {
        final end = (distance + 6).clamp(0, metric.length).toDouble();
        canvas.drawPath(metric.extractPath(distance, end), paint);
        distance += 10;
      }
    }
  }

  @override
  bool shouldRepaint(covariant _DashedBorderPainter oldDelegate) =>
      oldDelegate.color != color || oldDelegate.radius != radius;
}

/// Soft pill segmented control matching the Cozy Diorama `.seg` component.
class SegmentedControl extends StatelessWidget {
  const SegmentedControl({
    super.key,
    required this.options,
    required this.value,
    required this.onChanged,
    this.expand = true,
  });

  final List<({String key, String label})> options;
  final String value;
  final ValueChanged<String> onChanged;
  final bool expand;

  @override
  Widget build(BuildContext context) {
    final c = context.ink;
    final children = <Widget>[];
    for (var i = 0; i < options.length; i++) {
      final option = options[i];
      final active = option.key == value;
      final item = GestureDetector(
        onTap: () => onChanged(option.key),
        behavior: HitTestBehavior.opaque,
        child: Container(
          constraints: const BoxConstraints(minHeight: 30),
          padding: const EdgeInsets.symmetric(horizontal: 10, vertical: 7),
          alignment: Alignment.center,
          decoration: BoxDecoration(
            color: active ? c.card : Colors.transparent,
            borderRadius: BorderRadius.circular(11),
            boxShadow: active
                ? [
                    BoxShadow(
                      color: c.shadow.withOpacity(c.shadowOpacity * 0.5),
                      blurRadius: 6,
                      offset: const Offset(0, 2),
                    ),
                  ]
                : null,
          ),
          child: Text(
            option.label,
            maxLines: 1,
            overflow: TextOverflow.ellipsis,
            style: TextStyle(
              fontSize: 11.5,
              height: 1.3,
              fontWeight: FontWeight.w800,
              color: active ? c.ink : c.inkMuted,
            ),
          ),
        ),
      );
      if (i > 0) children.add(const SizedBox(width: 3));
      children.add(expand ? Expanded(child: item) : item);
    }
    return Container(
      decoration: BoxDecoration(
        color: c.chipBg,
        borderRadius: BorderRadius.circular(14),
      ),
      padding: const EdgeInsets.all(3),
      child: Row(
        mainAxisSize: expand ? MainAxisSize.max : MainAxisSize.min,
        children: children,
      ),
    );
  }
}

/// Pill chips for multi-option choice, matching the Cozy `.chip` component.
class ChipSelector extends StatelessWidget {
  const ChipSelector({
    super.key,
    required this.options,
    required this.value,
    required this.onChanged,
  });

  final List<({String key, String label})> options;
  final String value;
  final ValueChanged<String> onChanged;

  @override
  Widget build(BuildContext context) {
    final c = context.ink;
    return Wrap(
      spacing: 7,
      runSpacing: 7,
      children: options.map((option) {
        final active = option.key == value;
        return CozyPressable(
          onTap: () => onChanged(option.key),
          scaleTo: 0.96,
          semanticLabel: option.label,
          child: Container(
            padding: const EdgeInsets.symmetric(horizontal: 11, vertical: 7),
            decoration: BoxDecoration(
              color: active ? c.ink : c.card,
              borderRadius: BorderRadius.circular(999),
              border: Border.all(color: active ? c.ink : c.line),
            ),
            child: Text(
              option.label,
              style: TextStyle(
                color: active ? c.ctaText : c.inkLight,
                fontSize: 11.5,
                fontWeight: FontWeight.w800,
              ),
            ),
          ),
        );
      }).toList(),
    );
  }
}

/// Full-width call-to-action pill matching [CozyPrimaryButton].
class PrimaryButton extends StatelessWidget {
  const PrimaryButton({
    super.key,
    required this.label,
    required this.onPressed,
    this.accent = true,
    this.busy = false,
    this.padding,
  });

  final String label;
  final VoidCallback? onPressed;
  final bool accent;
  final bool busy;
  final EdgeInsetsGeometry? padding;

  @override
  Widget build(BuildContext context) {
    final c = context.ink;
    final bg = accent ? c.ctaBg : c.buttonBg;
    final fg = accent ? c.ctaText : c.buttonText;
    final active = onPressed != null && !busy;
    return CozyPressable(
      onTap: active ? onPressed : null,
      scaleTo: 0.985,
      semanticLabel: label,
      child: Opacity(
        opacity: active ? 1 : 0.45,
        child: Container(
          width: double.infinity,
          constraints: const BoxConstraints(minHeight: 48),
          alignment: Alignment.center,
          padding: padding ??
              const EdgeInsets.symmetric(horizontal: 18, vertical: 12),
          decoration: BoxDecoration(
            color: bg,
            borderRadius: BorderRadius.circular(999),
            boxShadow: active
                ? [
                    BoxShadow(
                      color: c.shadow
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
                  child: CircularProgressIndicator(strokeWidth: 2, color: fg),
                )
              : Text(
                  label,
                  style: TextStyle(
                    color: fg,
                    fontSize: 14,
                    height: 1.35,
                    fontWeight: FontWeight.w800,
                    letterSpacing: 0.2,
                  ),
                ),
        ),
      ),
    );
  }
}

/// Full-width secondary pill matching [CozySecondaryButton].
class SecondaryButton extends StatelessWidget {
  const SecondaryButton({
    super.key,
    required this.label,
    required this.onPressed,
  });

  final String label;
  final VoidCallback? onPressed;

  @override
  Widget build(BuildContext context) {
    final c = context.ink;
    return CozyPressable(
      onTap: onPressed,
      scaleTo: 0.985,
      semanticLabel: label,
      child: Opacity(
        opacity: onPressed == null ? 0.45 : 1,
        child: Container(
          width: double.infinity,
          constraints: const BoxConstraints(minHeight: 48),
          alignment: Alignment.center,
          padding: const EdgeInsets.symmetric(horizontal: 18, vertical: 12),
          decoration: BoxDecoration(
            color: c.card,
            borderRadius: BorderRadius.circular(999),
            border: Border.all(color: c.cardBorder),
          ),
          child: Text(
            label,
            style: TextStyle(
              color: c.ink,
              fontSize: 14,
              height: 1.35,
              fontWeight: FontWeight.w800,
            ),
          ),
        ),
      ),
    );
  }
}

class LoadingView extends StatelessWidget {
  const LoadingView({super.key, this.color});

  final Color? color;

  @override
  Widget build(BuildContext context) {
    return Center(
      child: CircularProgressIndicator(
        color: color ?? context.ink.accent,
        strokeWidth: 2.5,
      ),
    );
  }
}

class EmptyHint extends StatelessWidget {
  const EmptyHint(this.text, {super.key, this.padding});

  final String text;
  final EdgeInsetsGeometry? padding;

  @override
  Widget build(BuildContext context) {
    return Padding(
      padding:
          padding ?? const EdgeInsets.symmetric(vertical: 32, horizontal: 20),
      child: Center(
        child: Text(
          text,
          textAlign: TextAlign.center,
          style: TextStyle(color: context.ink.inkMuted, fontSize: 13),
        ),
      ),
    );
  }
}

/// Rounded warm card matching [CozyGroup] (20pt radius + soft shadow).
class InkCard extends StatelessWidget {
  const InkCard({
    super.key,
    required this.child,
    this.padding = const EdgeInsets.all(16),
    this.margin,
    this.color,
    this.borderColor,
  });

  final Widget child;
  final EdgeInsetsGeometry padding;
  final EdgeInsetsGeometry? margin;
  final Color? color;
  final Color? borderColor;

  @override
  Widget build(BuildContext context) {
    final c = context.ink;
    return Container(
      margin: margin,
      padding: padding,
      decoration: BoxDecoration(
        color: color ?? c.card,
        borderRadius: BorderRadius.circular(20),
        border: Border.all(color: borderColor ?? c.cardBorder),
        boxShadow: [
          BoxShadow(
            color: c.shadow.withOpacity(c.shadowOpacity * 0.45),
            blurRadius: 14,
            offset: const Offset(0, 6),
          ),
        ],
      ),
      child: child,
    );
  }
}

void showToast(BuildContext context, String message) {
  final c = context.inkRead;
  ScaffoldMessenger.of(context)
    ..hideCurrentSnackBar()
    ..showSnackBar(
      SnackBar(
        content: Text(message),
        duration: const Duration(seconds: 2),
        behavior: SnackBarBehavior.floating,
        backgroundColor: c.ctaBg,
        shape: RoundedRectangleBorder(
          borderRadius: BorderRadius.circular(999),
        ),
      ),
    );
}

Future<bool> confirmDialog(
  BuildContext context, {
  required String title,
  String? message,
  String? confirmLabel,
  String? cancelLabel,
}) async {
  final c = context.inkRead;
  final result = await showDialog<bool>(
    context: context,
    builder: (dialogContext) => AlertDialog(
      backgroundColor: c.card,
      shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(20)),
      title: Text(
        title,
        style: TextStyle(
          fontSize: 16,
          fontWeight: FontWeight.w800,
          height: 1.3,
          color: c.ink,
        ),
      ),
      content: message == null
          ? null
          : Text(
              message,
              style: TextStyle(
                color: c.inkLight,
                fontSize: 13,
                height: 1.45,
              ),
            ),
      actions: [
        TextButton(
          onPressed: () => Navigator.of(dialogContext).pop(false),
          child: Text(
            cancelLabel ?? '取消',
            style: TextStyle(
              color: c.inkMuted,
              fontWeight: FontWeight.w700,
            ),
          ),
        ),
        TextButton(
          onPressed: () => Navigator.of(dialogContext).pop(true),
          child: Text(
            confirmLabel ?? '确定',
            style: TextStyle(color: c.accent, fontWeight: FontWeight.w800),
          ),
        ),
      ],
    ),
  );
  return result ?? false;
}

void copyToClipboard(String text) {
  Clipboard.setData(ClipboardData(text: text));
}
