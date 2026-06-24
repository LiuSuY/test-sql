> 🧪 **测试设计师** | 步骤 1/5 | 74.1s

---

```json
[
  {
    "test_name": "test_valid_user_creation",
    "test_type": "unit",
    "input_data": {
      "name": "John Doe",
      "email": "john@example.com",
      "age": 30
    },
    "expected_output": {
      "status": 201,
      "message": "User created successfully",
      "user_id": "unique_id"
    },
    "priority": "high"
  },
  {
    "test_name": "test_invalid_email_format",
    "test_type": "unit",
    "input_data": {
      "name": "Jane Smith",
      "email": "invalid-email",
      "age": 25
    },
    "expected_output": {
      "status": 400,
      "message": "Invalid email format"
    },
    "priority": "high"
  },
  {
    "test_name": "test_duplicate_email",
    "test_type": "integration",
    "input_data": {
      "name": "Alice Johnson",
      "email": "duplicate@example.com",
      "age": 28
    },
    "expected_output": {
      "status": 409,
      "message": "Email already exists"
    },
    "priority": "high"
  },
  {
    "test_name": "test_age_boundary_negative",
    "test_type": "boundary",
    "input_data": {
      "name": "Bob Test",
      "email": "bob@example.com",
      "age": -1
    },
    "expected_output": {
      "status": 400,
      "message": "Age must be positive"
    },
    "priority": "medium"
  },
  {
    "test_name": "test_age_boundary_zero",
    "test_type": "boundary",
    "input_data": {
      "name": "Charlie Zero",
      "email": "charlie@example.com",
      "age": 0
    },
    "expected_output": {
      "status": 400,
      "message": "Age must be positive"
    },
    "priority": "medium"
  },
  {
    "test_name": "test_age_boundary_maximum",
    "test_type": "boundary",
    "input_data": {
      "name": "Diana Max",
      "email": "diana@example.com",
      "age": 150
    },
    "expected_output": {
      "status": 400,
      "message": "Age exceeds maximum allowed"
    },
    "priority": "medium"
  },
  {
    "test_name": "test_missing_required_fields",
    "test_type": "unit",
    "input_data": {
      "name": "",
      "email": "",
      "age": null
    },
    "expected_output": {
      "status": 400,
      "message": "Missing required fields"
    },
    "priority": "high"
  },
  {
    "test_name": "test_name_too_long",
    "test_type": "boundary",
    "input_data": {
      "name": "A".repeat(101),
      "email": "longname@example.com",
      "age": 35
    },
    "expected_output": {
      "status": 400,
      "message": "Name exceeds maximum length"
    },
    "priority": "medium"
  },
  {
    "test_name": "test_user_retrieval_by_id",
    "test_type": "integration",
    "input_data": {
      "method": "GET",
      "path": "/users/{id}"
    },
    "expected_output": {
      "status": 200,
      "user": {
        "id": "existing_id",
        "name": "John Doe",
        "email": "john@example.com"
      }
    },
    "priority": "high"
  },
  {
    "test_name": "test_user_not_found",
    "test_type": "integration",
    "input_data": {
      "method": "GET",
      "path": "/users/nonexistent_id"
    },
    "expected_output": {
      "status": 404,
      "message": "User not found"
    },
    "priority": "medium"
  },
  {
    "test_name": "test_user_update_partial",
    "test_type": "integration",
    "input_data": {
      "method": "PATCH",
      "path": "/users/{id}",
      "body": {
        "name": "Updated Name"
      }
    },
    "expected_output": {
      "status": 200,
      "user": {
        "id": "existing_id",
        "name": "Updated Name",
        "email": "original@example.com"
      }
    },
    "priority": "medium"
  },
  {
    "test_name": "test_user_delete",
    "test_type": "integration",
    "input_data": {
      "method": "DELETE",
      "path": "/users/{id}"
    },
    "expected_output": {
      "status": 204,
      "message": "User deleted successfully"
    },
    "priority": "high"
  },
  {
    "test_name": "test_auth_token_required",
    "test_type": "security",
    "input_data": {
      "method": "GET",
      "path": "/users/me",
      "headers": {}
    },
    "expected_output": {
      "status": 401,
      "message": "Authentication required"
    },
    "priority": "critical"
  },
  {
    "test_name": "test_invalid_auth_token",
    "test_type": "security",
    "input_data": {
      "method": "GET",
      "path": "/users/me",
      "headers": {
        "Authorization": "Bearer invalid_token"
      }
    },
    "expected_output": {
      "status": 401,
      "message": "Invalid token"
    },
    "priority": "critical"
  },
  {
    "test_name": "test_rate_limiting",
    "test_type": "performance",
    "input_data": {
      "requests": 100,
      "endpoint": "/users",
      "timeframe": "1 minute"
    },
    "expected_output": {
      "status": 429,
      "message": "Rate limit exceeded",
      "successful_requests": 50,
      "throttled_requests": 50
    },
    "priority": "high"
  },
  {
    "test_name": "test_sql_injection_prevention",
    "test_type": "security",
    "input_data": {
      "search_query": "' OR '1'='1";
      "DROP TABLE users;--"
    },
    "expected_output": {
      "status": 400,
      "message": "Invalid query parameter"
    },
    "priority": "critical"
  },
  {
    "test_name": "test_concurrent_user_creation",
    "test_type": "performance",
    "input_data": {
      "concurrent_requests": 50,
      "payload": {
        "name": "Concurrent User",
        "email": "concurent_{i}@example.com",
        "age": 25
      }
    },
    "expected_output": {
      "successful_creations": 50,
      "failed_creations": 0,
      "avg_response_time_ms": 150
    },
    "priority": "high"
  },
  {
    "test_name": "test_email_validation_patterns",
    "test_type": "unit",
    "input_data": [
      {
        "email": "user@domain.com",
        "expected": true
      },
      {
        "email": "user.name@sub.domain.com",
        "expected": true
      },
      {
        "email": "user@domain",
        "expected": false
      },
      {
        "email": "@domain.com",
        "expected": false
      },
      {
        "email": "user@",
        "expected": false
      }
    ],
    "expected_output": "Validation results match expected boolean values",
    "priority": "medium"
  },
  {
    "test_name": "test_password_strength_enforcement",
    "test_type": "security",
    "input_data": {
      "password": "weak"
    },
    "expected_output": {
      "status": 400,
      "message": "Password must contain at least 8 characters, one uppercase, one lowercase, one number"
    },
    "priority": "critical"
  },
  {
    "test_name": "test_bulk_user_import",
    "test_type": "integration",
    "input_data": {
      "method": "POST",
      "path": "/users/bulk",
      "body": [
        {
          "name": "Bulk User 1",
          "email": "bulk1@example.com",
          "age": 25
        },
        {
          "name": "Bulk User 2",
          "email": "bulk2@example.com",
          "age": 30
        }
      ]
    },
    "expected_output": {
      "status": 201,
      "created_count": 2,
      "failed_users": []
    },
    "priority": "medium"
  },
  {
    "test_name": "test_pagination_parameters",
    "test_type": "unit",
    "input_data": {
      "page": 1,
      "limit": 10,
      "sort": "name",
      "order": "asc"
    },
    "expected_output": {
      "status": 200,
      "data": ["user1", "user2"],
      "total": 100,
      "page": 1,
      "limit": 10,
      "has_more": true
    },
    "priority": "low"
  },
  {
    "test_name": "test_search_functionality",
    "test_type": "integration",
    "input_data": {
      "method": "GET",
      "path": "/users/search",
      "query": {
        "name": "John",
        "email_domain": "example.com"
      }
    },
    "expected_output": {
      "status": 200,
      "results": [
        {
          "id": "1",
          "name": "John Doe",
          "email": "john@example.com"
        }
      ],
      "count": 1
    },
    "priority": "medium"
  },
  {
    "test_name": "test_data_export_format",
    "test_type": "integration",
    "input_data": {
      "method": "GET",
      "path": "/users/export",
      "format": "csv"
    },
    "expected_output": {
      "status": 200,
      "content_type": "text/csv",
      "file_size_bytes": 1024,
      "record_count": 50
    },
    "priority": "low"
  },
  {
    "test_name": "test_webhook_delivery",
    "test_type": "integration",
    "input_data": {
      "event": "user.created",
      "payload": {
        "user_id": "123",
        "timestamp": "2024-01-01T00:00:00Z"
      },
      "webhook_url": "https://callback.example.com/hook"
    },
    "expected_output": {
      "delivery_status": "success",
      "response_code": 200,
      "retry_count": 0
    },
    "priority": "medium"
  }
]
```