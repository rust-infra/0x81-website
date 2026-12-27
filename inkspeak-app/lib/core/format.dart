String formatDateHeader(String lang) {
  final now = DateTime.now();
  if (lang == 'zh-CN') {
    const weekdays = '日一二三四五六';
    return '${now.year}年${now.month}月${now.day}日 · 周${weekdays[now.weekday % 7]}';
  }
  const months = [
    'January',
    'February',
    'March',
    'April',
    'May',
    'June',
    'July',
    'August',
    'September',
    'October',
    'November',
    'December',
  ];
  const weekdays = ['Mon', 'Tue', 'Wed', 'Thu', 'Fri', 'Sat', 'Sun'];
  return '${months[now.month - 1]} ${now.day} · ${weekdays[now.weekday - 1]}';
}

String formatClockMs(int ms) {
  final total = (ms / 1000).floor();
  final minutes = total ~/ 60;
  final seconds = total % 60;
  return '${minutes.toString().padLeft(2, '0')}:${seconds.toString().padLeft(2, '0')}';
}

String formatDurationSeconds(int seconds) => formatClockMs(seconds * 1000);

String dateKey(DateTime date) {
  final month = date.month.toString().padLeft(2, '0');
  final day = date.day.toString().padLeft(2, '0');
  return '${date.year}-$month-$day';
}
