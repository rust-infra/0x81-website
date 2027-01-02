import 'dart:async';
import 'dart:convert';
import 'dart:io';
import 'dart:typed_data';

import 'package:http/http.dart' as http;

import 'i18n.dart';

class ApiException implements Exception {
  ApiException(this.status, this.message, [this.reason, this.details]);

  final int status;
  final String message;
  final String? reason;
  final Map<String, dynamic>? details;

  @override
  String toString() => message;
}

class InkApiClient {
  InkApiClient({
    required this.baseUrl,
    required this.authBase,
    String? httpBase,
    required this.getToken,
    http.Client? httpClient,
  })  : httpBase = httpBase ?? baseUrl,
        _httpClient = httpClient ?? http.Client();

  final String baseUrl;
  final String authBase;
  final String httpBase;
  final Future<String?> Function() getToken;
  final http.Client _httpClient;

  Future<dynamic> request(
    String path, {
    String method = 'GET',
    Object? body,
    Map<String, String>? headers,
    bool auth = true,
    String? overrideBase,
    Duration timeout = const Duration(seconds: 45),
  }) async {
    final requestHeaders = <String, String>{...?headers};
    if (auth) {
      final token = await getToken();
      if (token == null || token.trim().isEmpty) {
        throw ApiException(401, tr('notLoggedIn'));
      }
      requestHeaders['Authorization'] = 'Bearer $token';
    }

    String? encodedBody;
    if (body != null) {
      if (body is String) {
        encodedBody = body;
      } else {
        encodedBody = jsonEncode(body);
        requestHeaders.putIfAbsent('Content-Type', () => 'application/json');
      }
    }

    final uri = Uri.parse('${overrideBase ?? baseUrl}$path');
    try {
      final request = http.Request(method, uri)..headers.addAll(requestHeaders);
      if (encodedBody != null) request.body = encodedBody;
      final streamed = await _httpClient.send(request).timeout(timeout);
      final response = await http.Response.fromStream(streamed);
      return _decode(response);
    } on ApiException {
      rethrow;
    } on TimeoutException {
      throw ApiException(0, tr('requestFailed', {'status': 'timeout'}));
    } on SocketException catch (error) {
      throw ApiException(0, error.message);
    } on http.ClientException catch (error) {
      throw ApiException(0, error.message);
    }
  }

  Future<dynamic> microRequest(
    String service,
    String method, {
    Object? body,
    bool auth = true,
    Duration timeout = const Duration(seconds: 45),
  }) async {
    final requestHeaders = <String, String>{
      'Content-Type': 'application/json',
      'Micro-Service': service,
      'Micro-Method': method,
      'Accept-Language': currentLanguageCode,
    };
    if (auth) {
      final token = await getToken();
      if (token == null || token.trim().isEmpty) {
        throw ApiException(401, tr('notLoggedIn'));
      }
      requestHeaders['Authorization'] = 'Bearer $token';
    }
    final payload = jsonEncode(
      body == null ? <String, dynamic>{} : _convertKeys(body, _snakeToCamel),
    );
    final base = baseUrl.replaceFirst(RegExp(r'/+$'), '');
    final uri = Uri.parse('$base/api/v1');
    try {
      final request = http.Request('POST', uri)
        ..headers.addAll(requestHeaders)
        ..body = payload;
      final streamed = await _httpClient.send(request).timeout(timeout);
      final response = await http.Response.fromStream(streamed);
      return _decodeMicro(response);
    } on ApiException {
      rethrow;
    } on TimeoutException {
      throw ApiException(0, tr('requestFailed', {'status': 'timeout'}));
    } on SocketException catch (error) {
      throw ApiException(0, error.message);
    } on http.ClientException catch (error) {
      throw ApiException(0, error.message);
    }
  }

  Future<dynamic> sendMultipart(
    http.MultipartRequest request, {
    Duration timeout = const Duration(seconds: 90),
  }) async {
    final token = await getToken();
    if (token == null || token.trim().isEmpty) {
      throw ApiException(401, tr('notLoggedIn'));
    }
    request.headers['Authorization'] = 'Bearer $token';
    try {
      final streamed = await _httpClient.send(request).timeout(timeout);
      final response = await http.Response.fromStream(streamed);
      return _decode(response);
    } on TimeoutException {
      throw ApiException(0, tr('requestFailed', {'status': 'timeout'}));
    } on SocketException catch (error) {
      throw ApiException(0, error.message);
    }
  }

  Future<Uint8List> requestBytes(
    String path, {
    String method = 'GET',
    Object? body,
    bool auth = true,
    String? overrideBase,
    Duration timeout = const Duration(seconds: 30),
  }) async {
    final requestHeaders = <String, String>{};
    if (auth) {
      final token = await getToken();
      if (token == null || token.trim().isEmpty) {
        throw ApiException(401, tr('notLoggedIn'));
      }
      requestHeaders['Authorization'] = 'Bearer $token';
    }
    String? encodedBody;
    if (body != null) {
      if (body is String) {
        encodedBody = body;
      } else {
        encodedBody = jsonEncode(body);
        requestHeaders.putIfAbsent('Content-Type', () => 'application/json');
      }
    }
    try {
      final request = http.Request(
        method,
        Uri.parse('${overrideBase ?? baseUrl}$path'),
      )..headers.addAll(requestHeaders);
      if (encodedBody != null) request.body = encodedBody;
      final streamed = await _httpClient.send(request).timeout(timeout);
      final response = await http.Response.fromStream(streamed);
      if (response.statusCode < 200 || response.statusCode >= 300) {
        Map<String, dynamic>? error;
        try {
          final decoded = jsonDecode(response.body);
          if (decoded is Map && decoded['error'] is Map) {
            error = Map<String, dynamic>.from(decoded['error'] as Map);
          }
        } catch (_) {}
        throw ApiException(
          response.statusCode,
          (error?['message']?.toString().isNotEmpty ?? false)
              ? error!['message'].toString()
              : tr('requestFailed', {'status': response.statusCode}),
          error?['reason']?.toString(),
          error,
        );
      }
      return response.bodyBytes;
    } on TimeoutException {
      throw ApiException(0, tr('requestFailed', {'status': 'timeout'}));
    } on SocketException catch (error) {
      throw ApiException(0, error.message);
    }
  }

  void close() => _httpClient.close();

  dynamic _decode(http.Response response) {
    dynamic decoded;
    if (response.body.isNotEmpty) {
      try {
        decoded = jsonDecode(response.body);
      } catch (_) {
        decoded = null;
      }
    }
    final ok = response.statusCode >= 200 && response.statusCode < 300;
    final success = decoded is Map ? decoded['success'] : null;
    if (!ok || success == false) {
      Map<String, dynamic>? error;
      if (decoded is Map && decoded['error'] is Map) {
        error = Map<String, dynamic>.from(decoded['error'] as Map);
      }
      final message = error?['message']?.toString();
      throw ApiException(
        response.statusCode,
        message != null && message.isNotEmpty
            ? message
            : tr('requestFailed', {'status': response.statusCode}),
        error?['reason']?.toString(),
        error,
      );
    }
    if (decoded is Map && decoded.containsKey('data')) return decoded['data'];
    return decoded;
  }

  dynamic _decodeMicro(http.Response response) {
    dynamic decoded;
    if (response.body.isNotEmpty) {
      try {
        decoded = jsonDecode(response.body);
      } catch (_) {
        decoded = null;
      }
    }
    final map = decoded is Map ? _asMap(decoded) : <String, dynamic>{};
    final ok = response.statusCode >= 200 && response.statusCode < 300;
    if (!ok) {
      final error = _asMap(map['error']);
      final fields = _asMap(error['fields'] ?? map['fields']);
      final message = _nonEmptyString(map['detail']) ??
          _nonEmptyString(map['message']) ??
          _nonEmptyString(error['message']) ??
          tr('requestFailed', {'status': response.statusCode});
      throw ApiException(
        response.statusCode,
        message,
        _nonEmptyString(error['reason']) ?? _nonEmptyString(fields['reason']),
        map,
      );
    }
    final result = _asMap(map['result']);
    final rawErrCode = result['errCode'];
    final errCode = rawErrCode is num ? rawErrCode.toInt() : 0;
    if (errCode != 0) {
      final fields = _asMap(result['fields']);
      final status = errCode ~/ 100;
      final message = _nonEmptyString(result['message']) ??
          tr('requestFailed', {'status': status});
      throw ApiException(
        status,
        message,
        _nonEmptyString(fields['reason']),
        fields,
      );
    }
    return _convertKeys(map, _camelToSnake);
  }
}

Map<String, dynamic> _asMap(dynamic value) {
  if (value is Map<String, dynamic>) return value;
  if (value is Map) return value.map((k, v) => MapEntry(k.toString(), v));
  return <String, dynamic>{};
}

String? _nonEmptyString(dynamic value) {
  if (value == null) return null;
  final text = value.toString();
  return text.isEmpty ? null : text;
}

dynamic _convertKeys(dynamic value, String Function(String) convert) {
  if (value is Map) {
    return value.map(
      (key, item) => MapEntry(
        convert(key.toString()),
        _convertKeys(item, convert),
      ),
    );
  }
  if (value is List) {
    return value.map((item) => _convertKeys(item, convert)).toList();
  }
  return value;
}

String _snakeToCamel(String key) {
  if (!key.contains('_')) return key;
  final parts = key.split('_').where((part) => part.isNotEmpty).toList();
  if (parts.isEmpty) return key;
  return parts.first +
      parts
          .skip(1)
          .map((part) => part[0].toUpperCase() + part.substring(1))
          .join();
}

String _camelToSnake(String key) {
  final out = StringBuffer();
  for (var i = 0; i < key.length; i++) {
    final char = key[i];
    final upper = char.toUpperCase();
    final lower = char.toLowerCase();
    if (upper == char && lower != char) {
      if (i > 0) out.write('_');
      out.write(lower);
    } else {
      out.write(char);
    }
  }
  return out.toString();
}
