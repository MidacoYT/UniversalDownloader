using System.Diagnostics;
using System.Net.Http.Headers;

namespace XvdTool.Streaming;

public sealed class HttpFileStream : Stream
{
    public string Url { get; }

    private readonly HttpClient _httpClient = new() { Timeout = TimeSpan.FromMinutes(10) };
    private long _contentLength = -1;

    private HttpFileStream(string url)
    {
        Url = url;
    }

    public static HttpFileStream Open(string url)
    {
        var stream = new HttpFileStream(url);
        stream.GetFileLength();
        return stream;
    }

    private void GetFileLength()
    {
        var request = new HttpRequestMessage(HttpMethod.Get, Url);
        request.Headers.Range = new RangeHeaderValue(0, 0);
        var response = _httpClient.Send(request);
        response.EnsureSuccessStatusCode();
        var contentRange = response.Content.Headers.ContentRange;
        if (contentRange == null || contentRange.Unit == "none")
            throw new InvalidOperationException("URL does not support 'Range:' header.");
        if (contentRange.Unit != "bytes")
            throw new InvalidOperationException($"URL supports 'Range:' header but uses invalid unit {contentRange.Unit}.");
        if (!contentRange.HasLength)
            throw new InvalidOperationException("URL supports 'Range:' header but did not respond with content length.");
        _contentLength = contentRange.Length!.Value;
    }

    private byte[] ReadRange(long position, int count)
    {
        var actualLength = Math.Min(position + count, _contentLength);
        if (position >= actualLength)
            return [];
        var buffer = new byte[checked((int)(actualLength - position))];
        Exception? lastError = null;
        for (var attempt = 1; attempt <= 5; attempt++)
        {
            try
            {
                using var request = new HttpRequestMessage(HttpMethod.Get, Url);
                request.Headers.Range = new RangeHeaderValue(position, actualLength - 1);
                using var response = _httpClient.Send(request, HttpCompletionOption.ResponseHeadersRead);
                response.EnsureSuccessStatusCode();
                using var stream = response.Content.ReadAsStream();
                var offset = 0;
                while (offset < buffer.Length)
                {
                    var read = stream.Read(buffer, offset, buffer.Length - offset);
                    if (read == 0) throw new EndOfStreamException("The server ended a ranged response before all requested bytes arrived.");
                    offset += read;
                }
                return buffer;
            }
            catch (Exception ex) when (ex is HttpRequestException or IOException or TaskCanceledException)
            {
                lastError = ex;
                if (attempt < 5) Thread.Sleep(TimeSpan.FromSeconds(Math.Min(attempt * 2, 10)));
            }
        }
        throw new IOException($"Failed to read URL range {position}-{actualLength - 1} after 5 attempts.", lastError);
    }
    public override int Read(byte[] buffer, int offset, int count)
    {
        var data = ReadRange(Position, count);
        if (data.Length == 0) return 0;
        data.CopyTo(buffer, offset);
        Position += data.Length;
        return data.Length;
    }

    public override int Read(Span<byte> buffer)
    {
        var data = ReadRange(Position, buffer.Length);
        if (data.Length == 0) return 0;
        data.AsSpan().CopyTo(buffer);
        Position += data.Length;
        return data.Length;
    }

    public override async Task<int> ReadAsync(byte[] buffer, int offset, int count, CancellationToken cancellationToken)
    {
        var data = await Task.Run(() => ReadRange(Position, count), cancellationToken);
        if (data.Length == 0) return 0;
        data.CopyTo(buffer, offset);
        Position += data.Length;
        return data.Length;
    }

    public override async ValueTask<int> ReadAsync(Memory<byte> buffer, CancellationToken cancellationToken = default)
    {
        var data = await Task.Run(() => ReadRange(Position, buffer.Length), cancellationToken);
        if (data.Length == 0) return 0;
        data.AsSpan().CopyTo(buffer.Span);
        Position += data.Length;
        return data.Length;
    }

    public override long Seek(long offset, SeekOrigin origin)
    {
        var newPosition = origin switch
        {
            SeekOrigin.Begin => offset,
            SeekOrigin.Current => Position + offset,
            SeekOrigin.End => _contentLength - offset,
            _ => throw new UnreachableException()
        };
        if (newPosition >= _contentLength)
            throw new IOException("Cannot seek past file end");
        Position = newPosition;
        return Position;
    }

    protected override void Dispose(bool disposing)
    {
        if (disposing) _httpClient.Dispose();
        base.Dispose(disposing);
    }

    public override bool CanRead => true;
    public override bool CanSeek => true;
    public override bool CanWrite => false;
    public override long Length => _contentLength;
    public override long Position { get; set; }

    #region Unimplemented Methods
    public override void SetLength(long value) => throw new NotImplementedException();
    public override void Flush() => throw new NotImplementedException();
    public override void Write(byte[] buffer, int offset, int count) => throw new NotImplementedException();
    #endregion
}
