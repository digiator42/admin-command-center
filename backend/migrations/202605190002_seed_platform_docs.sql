-- default onboarding document
INSERT INTO platform_docs (slug, title, markdown_body) VALUES (
    'security/rate-limiting',
    'Gritton Perimeter Hardening Guide',
    'Rate limiting inside Gritton is managed via thread-safe atomic window counters. Configure your bucket tokens directly in the middleware initialization loop.'
) ON CONFLICT DO NOTHING;
