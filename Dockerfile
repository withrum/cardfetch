#---distro---#
FROM debian:latest
#------copy-of-the-binary------#
COPY target/release/cardfetch /usr/local/bin/cardfetch
#---command---#
CMD ["/usr/local/bin/cardfetch"]
