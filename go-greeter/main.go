package main

import (
	"context"
	"flag"
	"fmt"
	"log"
	"net"

	pb "go-greeter/gen/greeter/v1"

	"google.golang.org/grpc"
	"google.golang.org/grpc/credentials/insecure"
)

var (
	mode = flag.String("mode", "server", "Run mode: server or client")
	addr = flag.String("addr", "127.0.0.1:50051", "Server address")
	name = flag.String("name", "World", "Name to greet (client mode)")
)

type greeterServer struct {
	pb.UnimplementedGreeterServiceServer
}

func (s *greeterServer) Greet(ctx context.Context, req *pb.GreetRequest) (*pb.GreetResponse, error) {
	log.Printf("Received greet request for: %s", req.Name)
	return &pb.GreetResponse{
		Message: fmt.Sprintf("Hello, %s! (from Go server)", req.Name),
	}, nil
}

func runServer(addr string) error {
	lis, err := net.Listen("tcp", addr)
	if err != nil {
		return fmt.Errorf("failed to listen: %w", err)
	}

	s := grpc.NewServer()
	pb.RegisterGreeterServiceServer(s, &greeterServer{})

	log.Printf("Go gRPC server listening on %s", addr)
	return s.Serve(lis)
}

func runClient(addr, name string) error {
	conn, err := grpc.NewClient(addr, grpc.WithTransportCredentials(insecure.NewCredentials()))
	if err != nil {
		return fmt.Errorf("failed to connect: %w", err)
	}
	defer conn.Close()

	client := pb.NewGreeterServiceClient(conn)

	resp, err := client.Greet(context.Background(), &pb.GreetRequest{Name: name})
	if err != nil {
		return fmt.Errorf("greet failed: %w", err)
	}

	fmt.Printf("Response: %s\n", resp.Message)
	return nil
}

func main() {
	flag.Parse()

	var err error
	switch *mode {
	case "server":
		err = runServer(*addr)
	case "client":
		err = runClient(*addr, *name)
	default:
		log.Fatalf("Unknown mode: %s. Use 'server' or 'client'", *mode)
	}

	if err != nil {
		log.Fatal(err)
	}
}
