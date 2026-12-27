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
    required this.getToken,
  });

  final String baseUrl;
  final String authBase;
  final Future<String?> Function() getToken;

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
    final client = http.Client();
    try {
      final request = http.Request(method, uri)..headers.addAll(requestHeaders);
      if (encodedBody != null) request.body = encodedBody;
      final streamed = await client.send(request).timeout(timeout);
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
    } finally {
      client.close();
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
    final client = http.Client();
    try {
      final streamed = await client.send(request).timeout(timeout);
      final response = await http.Response.fromStream(streamed);
      return _decode(response);
    } on TimeoutException {
      throw ApiException(0, tr('requestFailed', {'status': 'timeout'}));
    } on SocketException catch (error) {
      throw ApiException(0, error.message);
    } finally {
      client.close();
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
    final client = http.Client();
    try {
      final request = http.Request(
        method,
        Uri.parse('${overrideBase ?? baseUrl}$path'),
      )..headers.addAll(requestHeaders);
      if (encodedBody != null) request.body = encodedBody;
      final streamed = await client.send(request).timeout(timeout);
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
    } finally {
      client.close();
    }
  }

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
}
