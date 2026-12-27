import 'dart:math' as math;

import 'package:flutter/cupertino.dart';
import 'package:flutter/material.dart';

/// Cozy-styled page route used by every push / pushReplacement in InkSpeak.
///
/// On iOS/macOS it keeps the native opaque Cupertino slide and edge
/// swipe-back (no extra fade/scale overlay, so the page's edge shadow stays
/// aligned and there is no see-through double exposure). On other platforms
/// it uses a non-overlapping fade-through: the current page fades out first,
/// then the incoming page fades/lifts in.
class CozyPageRoute<T> extends MaterialPageRoute<T> {
  CozyPageRoute({
    required super.builder,
    super.settings,
    super.maintainState,
    super.fullscreenDialog,
  });

  @override
  Duration get transitionDuration => const Duration(milliseconds: 340);

  @override
  Duration get reverseTransitionDuration => const Duration(milliseconds: 280);

  @override
  Widget buildTransitions(
    BuildContext context,
    Animation<double> animation,
    Animation<double> secondaryAnimation,
    Widget child,
  ) {
    if (MediaQuery.disableAnimationsOf(context)) return child;
    // Delegate to the themed page transitions so route-level and direct
    // pushes share one choreography, including the iOS edge swipe-back.
    return Theme.of(context).pageTransitionsTheme.buildTransitions<T>(
          this,
          context,
          animation,
          secondaryAnimation,
          child,
        );
  }
}

/// Fade-through transition for in-page content swaps (tab pages, deck
/// switches, mode toggles, loading → content, sheets).
///
/// The outgoing child fades and settles out during the first half of the
/// duration; the incoming child then fades and settles in during the second
/// half. Give the child a distinct key when the content type changes.
class CozySwitcher extends StatelessWidget {
  const CozySwitcher({
    super.key,
    required this.child,
    this.duration = const Duration(milliseconds: 320),
    this.offset = const Offset(0, 0.035),
    this.scale = 0.985,
    this.alignment = Alignment.center,
    this.fit = StackFit.loose,
    this.layoutBuilder,
  });

  final Widget child;
  final Duration duration;
  final Offset offset;
  final double scale;
  final AlignmentGeometry alignment;
  final StackFit fit;
  final AnimatedSwitcherLayoutBuilder? layoutBuilder;

  @override
  Widget build(BuildContext context) {
    final reduceMotion = MediaQuery.disableAnimationsOf(context);
    final effective = reduceMotion ? Duration.zero : duration;
    return AnimatedSwitcher(
      duration: effective,
      reverseDuration: effective,
      switchInCurve: Curves.linear,
      switchOutCurve: Curves.linear,
      layoutBuilder: layoutBuilder ??
          (currentChild, previousChildren) => Stack(
                alignment: alignment,
                fit: fit,
                children: [
                  ...previousChildren,
                  if (currentChild != null) currentChild,
                ],
              ),
      transitionBuilder: (child, animation) => _CozySwitchTransition(
        animation: animation,
        offset: offset,
        scale: scale,
        child: child,
      ),
      child: child,
    );
  }
}

class _CozySwitchTransition extends StatelessWidget {
  const _CozySwitchTransition({
    required this.animation,
    required this.offset,
    required this.scale,
    required this.child,
  });

  // The outgoing child completes its fade before the incoming child starts,
  // so the two are never semi-transparent on top of each other (no double
  // exposure, no shadow seams).
  static const double _split = 0.5;

  final Animation<double> animation;
  final Offset offset;
  final double scale;
  final Widget child;

  @override
  Widget build(BuildContext context) {
    return AnimatedBuilder(
      animation: animation,
      child: child,
      builder: (context, child) {
        final incoming = animation.status != AnimationStatus.reverse;
        final local =
            ((animation.value - _split) / (1 - _split)).clamp(0.0, 1.0);
        final t = incoming
            ? Curves.easeOut.transform(local)
            : Curves.easeIn.transform(local);
        final settle = incoming
            ? Curves.easeOutCubic.transform(local)
            : Curves.easeInCubic.transform(local);
        final remaining = 1 - settle;
        return IgnorePointer(
          ignoring: !incoming,
          child: Opacity(
            opacity: t,
            child: Transform.translate(
              offset: Offset(offset.dx * remaining, offset.dy * remaining),
              child: Transform.scale(
                scale: math.max(0.0001, 1 - (1 - scale) * remaining),
                child: child,
              ),
            ),
          ),
        );
      },
    );
  }
}

/// Non-overlapping fade-through route transition.
///
/// The outgoing page fades out during the first [outEnd] of the route
/// animation, and the incoming page then fades in (with a subtle lift and
/// scale) during the remainder. Both directions mirror each other, and at no
/// point are two pages semi-transparent on top of each other, which avoids
/// double exposure and shadow seams.
class _CozyFadeThroughRoute extends StatelessWidget {
  const _CozyFadeThroughRoute({
    required this.animation,
    required this.secondaryAnimation,
    required this.child,
  });

  static const double _outEnd = 0.45;

  final Animation<double> animation;
  final Animation<double> secondaryAnimation;
  final Widget child;

  static final Animatable<double> _incomingOpacity = Tween<double>(
    begin: 0.0,
    end: 1.0,
  ).chain(
      CurveTween(curve: const Interval(_outEnd, 1.0, curve: Curves.easeOut)));

  static final Animatable<double> _coveredOpacity = Tween<double>(
    begin: 1.0,
    end: 0.0,
  ).chain(
      CurveTween(curve: const Interval(0.0, _outEnd, curve: Curves.easeIn)));

  static final Animatable<Offset> _incomingSlide = Tween<Offset>(
    begin: const Offset(0, 0.02),
    end: Offset.zero,
  ).chain(
    CurveTween(
      curve: const Interval(_outEnd, 1.0, curve: Curves.easeOutCubic),
    ),
  );

  static final Animatable<double> _incomingScale = Tween<double>(
    begin: 0.992,
    end: 1.0,
  ).chain(
    CurveTween(
      curve: const Interval(_outEnd, 1.0, curve: Curves.easeOutCubic),
    ),
  );

  @override
  Widget build(BuildContext context) {
    final incoming = FadeTransition(
      opacity: animation.drive(_incomingOpacity),
      child: SlideTransition(
        position: animation.drive(_incomingSlide),
        child: ScaleTransition(
          scale: animation.drive(_incomingScale),
          child: child,
        ),
      ),
    );
    return FadeTransition(
      opacity: secondaryAnimation.drive(_coveredOpacity),
      child: incoming,
    );
  }
}

/// Soft fade-through used for route pushes and pops on platforms without
/// the native iOS back-swipe.
class CozyPageTransitionsBuilder extends PageTransitionsBuilder {
  const CozyPageTransitionsBuilder();

  @override
  Widget buildTransitions<T>(
    PageRoute<T> route,
    BuildContext context,
    Animation<double> animation,
    Animation<double> secondaryAnimation,
    Widget child,
  ) {
    if (MediaQuery.disableAnimationsOf(context)) return child;
    return _CozyFadeThroughRoute(
      animation: animation,
      secondaryAnimation: secondaryAnimation,
      child: child,
    );
  }
}

/// iOS/macOS route transition: the native opaque Cupertino slide, edge
/// shadow and edge swipe-back gesture, untouched. Wrapping it in an extra
/// fade/scale overlay makes the incoming page translucent and breaks the
/// page's edge shadow alignment during the slide.
class CozyCupertinoPageTransitionsBuilder extends PageTransitionsBuilder {
  const CozyCupertinoPageTransitionsBuilder();

  @override
  Widget buildTransitions<T>(
    PageRoute<T> route,
    BuildContext context,
    Animation<double> animation,
    Animation<double> secondaryAnimation,
    Widget child,
  ) {
    return CupertinoRouteTransitionMixin.buildPageTransitions<T>(
      route,
      context,
      animation,
      secondaryAnimation,
      child,
    );
  }
}
